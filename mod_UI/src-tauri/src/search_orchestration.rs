use super::*;
use super::{append_search_log, log};

#[path = "search_package_pipeline.rs"]
mod search_package_pipeline;

#[allow(unused_imports)]
pub(crate) use search_package_pipeline::{
    has_found_result_for_package, is_retryable_error, search_one_package,
};

pub async fn search_packages(
    app: &AppHandle,
    run_id: u64,
    cancelled: &AtomicBool,
    state: &crate::SearchState,
    input: &str,
    settings: &Settings,
) -> Result<SearchResponse, String> {
    if run_id == 0 {
        return Err("检索任务 ID 无效".to_string());
    }
    let rules = if settings.use_filter {
        storage::load_input_rules(app)
    } else {
        InputRules {
            separators: Vec::new(),
            strip_quotes: true,
            strip_c_parens: true,
            comment_chars: Vec::new(),
            split_spaces: false,
            exclude_regex: Vec::new(),
            exclude_keywords: Vec::new(),
        }
    };
    let packages = deduplicate_search_inputs(parse_inputs_filtered(input, &rules)?);
    if packages.is_empty() {
        return Err("请输入至少一个有效的 R 包".to_string());
    }

    let client = build_client(settings)?;
    let budget = RequestBudget::new(MAX_SEARCH_HTTP_REQUESTS);
    let timed_out = AtomicBool::new(false);
    let deadline = Instant::now() + MAX_SEARCH_DURATION;
    let mut results = Vec::new();
    let mut logs = Vec::new();
    let mut cache_update: HashMap<String, PackageCacheEntry> = HashMap::new();
    let cache_stage_start = Instant::now();

    let cache_revision = storage::cache_revision();
    let cache = if settings.use_cache {
        match storage::load_cache(app) {
            Ok(cache) => cache,
            Err(error) => {
                log(app, run_id, &mut logs, &format!("缓存加载失败: {error}"));
                HashMap::new()
            }
        }
    } else {
        HashMap::new()
    };

    log(
        app,
        run_id,
        &mut logs,
        &format!(
            "开始多源检索（超时 {} 秒，最大并发 {}）",
            MAX_SEARCH_DURATION.as_secs(),
            settings.search_concurrency
        ),
    );

    let total = packages.len();
    let mut cache = cache;
    let cache_stage_ms = cache_stage_start.elapsed().as_millis() as u64;
    let search_stage_start = Instant::now();
    let mut processed = 0usize;
    let cache_index = index_cache(&cache);
    let round_text = RoundTextCache::new();

    while processed < packages.len() {
        while state.is_paused(run_id)
            && !cancelled.load(Ordering::SeqCst)
            && Instant::now() < deadline
        {
            sleep(SEARCH_STOP_POLL_INTERVAL).await;
        }
        if search_stopped(cancelled, &budget) || timed_out.load(Ordering::SeqCst) {
            break;
        }
        if Instant::now() >= deadline {
            timed_out.store(true, Ordering::SeqCst);
            break;
        }

        // 语义澄清：`batch_size` 恒等于剩余包数，因此外层 while 实际上单轮
        // 即顺序处理完全部剩余包，并不存在分批推进的语义；暂停/取消/预算/
        // 超时检查发生在每轮开头与每个包边界。保留现有结构仅为最小改动，
        // 后续如需真正的分批执行（如暂停检查点更密集）再行重构。
        let batch_size = packages.len() - processed;
        let batch = &packages[processed..processed + batch_size];
        let batch_start = processed;

        let mut batch_tasks = Vec::new();
        let cached_start = results.len();
        for (offset, package) in batch.iter().enumerate() {
            if cancelled.load(Ordering::SeqCst) || Instant::now() >= deadline {
                break;
            }
            let index = batch_start + offset;
            if state.is_package_cancelled(run_id, &package.name) {
                log(
                    app,
                    run_id,
                    &mut logs,
                    &format!("[{}/{}] {} 已取消", index + 1, total, package.name),
                );
                continue;
            }
            let cache_identity = if package.name.contains('/') {
                package.name.clone()
            } else {
                package.name.to_ascii_lowercase()
            };
            let cached_entry = cache_index
                .get(&cache_identity)
                .into_iter()
                .flatten()
                .copied()
                .filter(|entry| {
                    entry.is_trusted()
                        && (package.version.is_empty()
                            || version_compatible(&entry.version, &package.version))
                })
                .filter(|entry| {
                    if let Some(hint) = package.source_hint.as_deref() {
                        if !source_hint_matches_cache(hint, &entry.source) {
                            return false;
                        }
                    }
                    if entry.source == "github" {
                        crate::logic::normalize_github_repository(&package.name)
                            .is_some_and(|repository| entry.repository == repository)
                    } else {
                        matches!(
                            entry.source.as_str(),
                            "cran" | "bioc" | "biocGit" | "r-forge"
                        ) && entry.package_name.eq_ignore_ascii_case(&package.name)
                            && !package.name.contains('/')
                    }
                })
                .min_by_key(|entry| {
                    (
                        match entry.source.as_str() {
                            "cran" => 0,
                            "bioc" => 1,
                            "biocGit" => 2,
                            "github" => 3,
                            _ => 4,
                        },
                        &entry.repository,
                    )
                });

            if let Some(cached_entry) =
                cached_entry
                    .filter(|entry| entry.is_trusted())
                    .filter(|entry| {
                        package.version.is_empty()
                            || version_compatible(&entry.version, &package.version)
                    })
            {
                log(
                    app,
                    run_id,
                    &mut logs,
                    &format!("[{}/{}] {} (缓存命中)", index + 1, total, package.name),
                );
                results.push(SearchResult {
                    package: package.name.clone(),
                    requested_version: package.version.clone(),
                    latest_version: cached_entry.version.clone(),
                    repository: cached_entry.repository.clone(),
                    real_name: cached_entry.real_name.clone(),
                    source: cached_entry.source.clone(),
                    found: true,
                    message: "缓存命中".to_string(),
                    status: "found".to_string(),
                    stage: "cacheHit".to_string(),
                });
                tokio::task::yield_now().await;
                continue;
            } else if cached_entry.is_some() {
                log(
                    app,
                    run_id,
                    &mut logs,
                    &format!("[{}/{}] {} (缓存待验证)", index + 1, total, package.name),
                );
            }

            batch_tasks.push((index, package.clone()));
        }

        emit_result_batch(app, run_id, &results[cached_start..]);
        if batch_tasks.is_empty() {
            processed += batch_size;
            continue;
        }

        let mut futures = futures_util::stream::iter(batch_tasks)
            .map(|(index, package)| {
                let pkg = package.clone();
                let client_ref = &client;
                let settings_ref = settings;
                let cancelled_ref = cancelled;
                let budget_ref = &budget;
                let timed_out_ref = &timed_out;
                let round_text_ref = &round_text;
                async move {
                    let mut task_logs = Vec::new();
                    let mut task_results = Vec::new();
                    while state.is_paused(run_id)
                        && !cancelled_ref.load(Ordering::SeqCst)
                        && Instant::now() < deadline
                    {
                        sleep(SEARCH_STOP_POLL_INTERVAL).await;
                    }
                    if state.is_package_cancelled(run_id, &pkg.name)
                        || cancelled_ref.load(Ordering::SeqCst)
                        || Instant::now() >= deadline
                    {
                        return (task_results, task_logs);
                    }
                    let mut context = SearchContext {
                        failure_kind: Default::default(),
                        log_emitter: None,
                        client: client_ref,
                        settings: settings_ref,
                        round_text: round_text_ref,
                        cancelled: cancelled_ref,
                        budget: budget_ref,
                        deadline,
                        timed_out: timed_out_ref,
                        logs: &mut task_logs,
                        result_limit_reached: false,
                        github_rate_limited: false,
                    };
                    search_one_package(&mut context, &mut task_results, &pkg, index, total).await;
                    if state.is_package_cancelled(run_id, &pkg.name) {
                        task_results.clear();
                    }
                    (task_results, task_logs)
                }
            })
            .buffer_unordered(settings.search_concurrency.max(1));

        while let Some((task_results_inner, task_logs)) = futures.next().await {
            emit_log_batch(app, run_id, &task_logs);
            for msg in &task_logs {
                let _ = append_search_log(&mut logs, msg);
            }

            for result in &task_results_inner {
                let result_key = storage::package_cache_key(
                    &result.source,
                    &result.real_name,
                    &result.repository,
                );
                if result.found
                    && matches!(
                        result.source.as_str(),
                        "cran" | "cran-binary" | "bioc" | "biocGit" | "github" | "r-forge"
                    )
                {
                    let now = SystemTime::now()
                        .duration_since(UNIX_EPOCH)
                        .unwrap_or_default()
                        .as_secs()
                        .to_string();
                    let existing = cache_update
                        .get(&result_key)
                        .or_else(|| cache.get(&result_key));
                    cache_update.insert(result_key, cache_entry_from_result(result, existing, now));
                }
            }

            let batch_start = results.len();
            for result in task_results_inner {
                if results.len() >= MAX_SEARCH_RESULTS {
                    log(app, run_id, &mut logs, SEARCH_RESULTS_TRUNCATED_MESSAGE);
                    break;
                }
                let sanitized = sanitize_search_result_for_emit(result);
                results.push(sanitized.clone());
                tokio::task::yield_now().await;
            }
            emit_result_batch(app, run_id, &results[batch_start..]);
        }

        processed += batch_size;
    }

    drop(cache_index);
    for (key, entry) in &cache_update {
        cache.insert(key.clone(), entry.clone());
    }
    let search_stage_ms = search_stage_start.elapsed().as_millis() as u64;

    let final_message = if timed_out.load(Ordering::SeqCst) {
        "检索任务已超时停止"
    } else if search_stopped(cancelled, &budget) {
        "检索任务已停止"
    } else {
        "检索任务已完成"
    };
    log(app, run_id, &mut logs, final_message);

    if settings.use_cache {
        if let Err(error) = storage::save_search_cache(app, &cache, cache_revision) {
            log(app, run_id, &mut logs, &format!("缓存保存失败: {error}"));
        }
    }

    let dependency_stage_start = Instant::now();
    let dependency_graph = if settings.resolve_dependencies
        && !search_stopped(cancelled, &budget)
        && !timed_out.load(Ordering::SeqCst)
        && Instant::now() < deadline
    {
        log(app, run_id, &mut logs, "开始解析 R 包依赖关系图...");
        match await_or_stop(
            crate::dependency::resolve_dependencies(
                app,
                &client,
                &results,
                settings,
                cancelled,
                &budget,
                deadline,
                &round_text,
            ),
            cancelled,
            &budget,
            deadline,
        )
        .await
        .and_then(|result| result)
        {
            Ok(graph) => {
                log(
                    app,
                    run_id,
                    &mut logs,
                    &format!(
                        "依赖关系解析完成，共构建 {} 个包节点，{} 条依赖关系",
                        graph.summary.total_nodes, graph.summary.total_edges
                    ),
                );
                Some(graph)
            }
            Err(error) => {
                log(app, run_id, &mut logs, &format!("依赖解析失败: {error}"));
                None
            }
        }
    } else {
        None
    };

    log(
        app,
        run_id,
        &mut logs,
        &round_text.diagnostic_summary(MAX_SEARCH_HTTP_REQUESTS - budget.remaining()),
    );
    let stage_timings = vec![
        crate::models::SearchStageTiming {
            stage: "缓存与输入".to_string(),
            duration_ms: cache_stage_ms,
        },
        crate::models::SearchStageTiming {
            stage: "多源检索".to_string(),
            duration_ms: search_stage_ms,
        },
        crate::models::SearchStageTiming {
            stage: "依赖解析".to_string(),
            duration_ms: dependency_stage_start.elapsed().as_millis() as u64,
        },
    ];
    Ok(SearchResponse {
        run_id,
        results,
        logs,
        stopped: timed_out.load(Ordering::SeqCst)
            || search_stopped(cancelled, &budget)
            || Instant::now() >= deadline,
        stage_timings,
        dependency_graph,
    })
}

fn source_hint_matches_cache(hint: &str, source: &str) -> bool {
    hint.eq_ignore_ascii_case(source)
        || (hint.eq_ignore_ascii_case("bioc") && source.eq_ignore_ascii_case("biocGit"))
}

fn deduplicate_search_inputs(packages: Vec<PackageInput>) -> Vec<PackageInput> {
    let mut unique = Vec::with_capacity(packages.len());
    let mut seen = std::collections::HashSet::with_capacity(packages.len());
    for package in packages {
        let identity = (
            package.name.to_ascii_lowercase(),
            package.version.clone(),
            package
                .source_hint
                .as_deref()
                .unwrap_or_default()
                .to_ascii_lowercase(),
        );
        if seen.insert(identity) {
            unique.push(package);
        }
    }
    unique
}

#[cfg(test)]
mod deduplication_tests {
    use super::{deduplicate_search_inputs, source_hint_matches_cache};
    use crate::models::PackageInput;

    fn package(name: &str, version: &str, source: Option<&str>) -> PackageInput {
        PackageInput {
            raw: name.to_string(),
            name: name.to_string(),
            version: version.to_string(),
            source_hint: source.map(str::to_string),
        }
    }

    #[test]
    fn removes_only_equivalent_search_inputs_and_keeps_first_order() {
        let result = deduplicate_search_inputs(vec![
            package("dplyr", "", None),
            package("DPLYR", "", None),
            package("dplyr", "1.0.0", None),
            package("dplyr", "", Some("CRAN")),
            package("ggplot2", "", None),
        ]);

        assert_eq!(result.len(), 4);
        assert_eq!(result[0].name, "dplyr");
        assert_eq!(result[1].version, "1.0.0");
        assert_eq!(result[2].source_hint.as_deref(), Some("CRAN"));
        assert_eq!(result[3].name, "ggplot2");
    }

    #[test]
    fn source_hint_matching_is_case_insensitive_and_keeps_bioc_alias() {
        assert!(source_hint_matches_cache("CRAN", "cran"));
        assert!(source_hint_matches_cache("BIOC", "biocGit"));
        assert!(!source_hint_matches_cache("github", "cran"));
    }
}

#[cfg(test)]
mod cache_lookup_tests {
    use crate::models::{PackageCacheEntry, PackageInput};
    use crate::search::search_cache::index_cache;

    #[test]
    fn ordinary_cache_candidate_matches_package_name_case_insensitively() {
        let entry = PackageCacheEntry {
            package_name: "Dplyr".to_string(),
            real_name: "Dplyr".to_string(),
            source: "cran".to_string(),
            version: "1.0.0".to_string(),
            repository: String::new(),
            cached_at: "1".to_string(),
            verified_count: 3,
            up_votes: 0,
            down_votes: 0,
            invalidated: false,
        };
        let mut cache = std::collections::HashMap::new();
        cache.insert("cran:dplyr".to_string(), entry);
        let index = index_cache(&cache);
        let package = PackageInput {
            raw: "dplyr".to_string(),
            name: "dplyr".to_string(),
            version: String::new(),
            source_hint: None,
        };
        let candidate = index
            .get(&package.name.to_ascii_lowercase())
            .and_then(|entries| {
                entries.iter().copied().find(|entry| {
                    entry.source == "cran"
                        && entry.package_name.eq_ignore_ascii_case(&package.name)
                        && entry.is_trusted()
                        && (package.version.is_empty() || entry.version == package.version)
                })
            });
        assert_eq!(
            candidate.map(|entry| entry.real_name.as_str()),
            Some("Dplyr")
        );
    }
}
