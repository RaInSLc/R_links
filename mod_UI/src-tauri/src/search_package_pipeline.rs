use super::*;

pub(crate) async fn search_one_package(
    context: &mut SearchContext<'_>,
    results: &mut Vec<SearchResult>,
    package: &PackageInput,
    index: usize,
    total: usize,
) {
    let mut loop_package = package.clone();
    let _ = context.take_failure();
    let mut has_retried_casing = false;
    let mut errors = Vec::new();

    let mut attempts = 0;
    loop {
        if context.should_stop() {
            break;
        }

        context.log(&format!(
            "[{}/{}] 检索 {}{}",
            index + 1,
            total,
            loop_package.name,
            if loop_package.version.is_empty() {
                String::new()
            } else {
                format!(" {}", loop_package.version)
            }
        ));

        let had_found_before = has_found_result_for_package(results, &loop_package.name);
        let source_hint = loop_package.source_hint.as_deref();
        if loop_package.name.contains('/') {
            match search_explicit_github(context, &loop_package).await {
                Ok(Some(result)) => {
                    results.push(result);
                }
                Ok(None) => {}
                Err(error) => {
                    errors.push(format!("GitHub仓库验证失败: {error}"));
                }
            }
        } else {
            if source_hint.is_none() || source_hint == Some("cran") {
                match search_cran(context, &loop_package).await {
                    Ok(Some(result)) => {
                        results.push(result);
                    }
                    Ok(None) => {}
                    Err(error) => {
                        context.log(&format!(
                            "CRAN 检索失败（{}）: {error}",
                            context.settings.cran_mirror
                        ));
                        errors.push(format!("CRAN 检索失败: {error}"));
                    }
                }
            }

            if (source_hint == Some("bioc")
                || (source_hint.is_none()
                    && (context.settings.full_search
                        || !has_found_result_for_package(results, &loop_package.name))))
                && !context.should_stop()
            {
                match search_bioconductor(context, &loop_package).await {
                    Ok(bioc_results) => {
                        for result in bioc_results {
                            results.push(result);
                        }
                    }
                    Err(error) => {
                        context.log(&format!("Bioconductor 检索失败: {error}"));
                        errors.push(format!("Bioconductor 检索失败: {error}"));
                    }
                }
            }

            if (source_hint == Some("r-forge")
                || (source_hint.is_none()
                    && (context.settings.full_search
                        || !has_found_result_for_package(results, &loop_package.name))))
                && !context.should_stop()
            {
                context.log("尝试 R-Forge 仓库检索...");
                match search_r_forge(context, &loop_package).await {
                    Ok(Some(result)) => results.push(result),
                    Ok(None) => {}
                    Err(error) => {
                        context.log(&format!("R-Forge 检索失败: {error}"));
                        errors.push(format!("R-Forge 检索失败: {error}"));
                    }
                }
            }

            if (source_hint == Some("github")
                || (source_hint.is_none()
                    && (context.settings.full_search
                        || !has_found_result_for_package(results, &loop_package.name))))
                && !context.should_stop()
            {
                match search_github(context, &loop_package).await {
                    Ok(github_results) => {
                        let mut casing_diff_name = None;
                        if !has_retried_casing {
                            for res in &github_results {
                                if res.found
                                    && !res.real_name.is_empty()
                                    && res.real_name != loop_package.name
                                    && res.real_name.eq_ignore_ascii_case(&loop_package.name)
                                {
                                    casing_diff_name = Some(res.real_name.clone());
                                    break;
                                }
                            }
                        }

                        if let Some(corrected_name) = casing_diff_name {
                            context.log(&format!(
                                "检测到包名大小写差异，纠正为: {}，重新进行检索...",
                                corrected_name
                            ));
                            results.retain(|r| !r.package.eq_ignore_ascii_case(&loop_package.name));

                            loop_package.name = corrected_name;
                            has_retried_casing = true;
                            continue;
                        }

                        for result in github_results {
                            results.push(result);
                        }
                    }
                    Err(error) => {
                        context.log(&format!("GitHub/R-Universe 检索失败: {error}"));
                        errors.push(format!("GitHub 检索失败: {error}"));
                    }
                }
            }
        }

        if results
            .iter()
            .any(|result| result.found && result.package.eq_ignore_ascii_case(&loop_package.name))
        {
            break;
        }
        if attempts < AUTO_RETRY_LIMIT
            && errors.iter().any(|error| is_retryable_error(error))
            && !context.should_stop()
        {
            attempts += 1;
            context.log(&format!(
                "{} 检索失败，等待 500 毫秒后自动重试 ({}/{})",
                loop_package.name, attempts, AUTO_RETRY_LIMIT
            ));
            if wait_before_retry(context).await.is_err() {
                break;
            }
            errors.clear();
            continue;
        }

        if !had_found_before
            && !has_found_result_for_package(results, &loop_package.name)
            && !context.should_stop()
        {
            let (message, status) = if context.timed_out.load(Ordering::SeqCst) {
                ("检索超时，部分来源未查询".to_string(), "timeout")
            } else if context.github_rate_limited {
                (
                    "GitHub API 频率限制，部分来源未查询".to_string(),
                    "rateLimited",
                )
            } else if !errors.is_empty() {
                let message = errors.join("; ");
                let status = context
                    .take_failure()
                    .unwrap_or(FailureKind::Network)
                    .status();
                (message, status)
            } else {
                ("所有来源均未找到".to_string(), "notFound")
            };
            results.push(SearchResult {
                package: loop_package.name.clone(),
                requested_version: loop_package.version.clone(),
                latest_version: String::new(),
                repository: String::new(),
                real_name: loop_package.name.clone(),
                source: "none".to_string(),
                found: false,
                message,
                status: status.to_string(),
                stage: "final".to_string(),
            });
        }

        break;
    }
}

async fn wait_before_retry(context: &SearchContext<'_>) -> Result<(), String> {
    await_or_stop(
        tokio::time::sleep(Duration::from_millis(500)),
        context.cancelled,
        context.budget,
        context.deadline,
    )
    .await
}

pub(crate) fn has_found_result_for_package(results: &[SearchResult], package_name: &str) -> bool {
    results.iter().any(|result| {
        result.found
            && (result.package.eq_ignore_ascii_case(package_name)
                || normalize_github_repository(package_name)
                    .as_deref()
                    .is_some_and(|repository| result.package.eq_ignore_ascii_case(repository)))
    })
}

/// 判断错误是否属于可自动重试的瞬态故障（网络抖动/超时/限流）。
///
/// P2-11：此前仅匹配中文关键词，而 `send_request` 透传的 reqwest/hyper
/// 底层错误为英文（如 "error sending request"、"connection refused"），
/// 导致真实网络故障几乎不触发重试。现同时覆盖中英文关键词；
/// 预算耗尽、用户取消与总超时仍由 `should_stop()` 把关，不会重试。
pub(crate) fn is_retryable_error(error: &str) -> bool {
    const RETRYABLE_KEYWORDS: &[&str] = &[
        // 中文错误消息关键词（保持既有判定范围）
        "超时",
        "限流",
        "网络",
        "请求",
        // reqwest / hyper 底层英文错误关键词
        "error sending request",
        "timed out",
        "timeout",
        "connection",
        "channel closed",
        "temporarily unavailable",
        "temporary failure",
    ];
    let lowered = error.to_lowercase();
    RETRYABLE_KEYWORDS
        .iter()
        .any(|keyword| lowered.contains(keyword))
}

#[cfg(test)]
mod retry_tests {
    use super::*;

    #[tokio::test]
    async fn final_failure_status_does_not_classify_display_message() {
        let settings = Settings::default();
        let client = build_client(&settings).unwrap();
        let cancelled = AtomicBool::new(false);
        let budget = RequestBudget::new(20);
        let timed_out = AtomicBool::new(false);
        let cache = RoundTextCache::new();
        let mut logs = Vec::new();
        let mut context = SearchContext {
            failure_kind: Default::default(),
            log_emitter: None,
            client: &client,
            settings: &settings,
            round_text: &cache,
            cancelled: &cancelled,
            budget: &budget,
            deadline: Instant::now() + Duration::from_secs(5),
            timed_out: &timed_out,
            logs: &mut logs,
            result_limit_reached: false,
            github_rate_limited: false,
        };
        MOCK_GET_TEXT.with(|mock| {
            *mock.borrow_mut() = Some(Box::new(|_| {
                Err("展示文字包含解析、UTF-8、429、超过大小限制".into())
            }))
        });
        let package = PackageInput {
            raw: "demo".into(),
            name: "demo".into(),
            version: String::new(),
            source_hint: Some("cran".into()),
        };
        let mut results = Vec::new();
        search_one_package(&mut context, &mut results, &package, 0, 1).await;
        MOCK_GET_TEXT.with(|mock| *mock.borrow_mut() = None);
        assert_eq!(results.len(), 1);
        assert_eq!(results[0].status, "error");
        assert!(results[0].message.contains("429"));
        println!(
            "EVIDENCE final_status=error despite misleading parse/429/size message; results=1"
        );
    }

    #[tokio::test]
    async fn retry_backoff_delays_without_consuming_budget_and_observes_stop() {
        let settings = Settings::default();
        let client = build_client(&settings).unwrap();
        let cancelled = AtomicBool::new(false);
        let budget = RequestBudget::new(2);
        let timed_out = AtomicBool::new(false);
        let mut logs = Vec::new();
        let round_text = RoundTextCache::new();
        let mut context = SearchContext {
            failure_kind: Default::default(),
            log_emitter: None,
            client: &client,
            settings: &settings,
            round_text: &round_text,
            cancelled: &cancelled,
            budget: &budget,
            deadline: Instant::now() + Duration::from_secs(5),
            timed_out: &timed_out,
            logs: &mut logs,
            result_limit_reached: false,
            github_rate_limited: false,
        };
        let started = Instant::now();
        wait_before_retry(&context).await.unwrap();
        assert!(started.elapsed() >= Duration::from_millis(500));
        assert_eq!(budget.remaining(), 2);

        let cancel = async {
            tokio::time::sleep(Duration::from_millis(10)).await;
            cancelled.store(true, Ordering::SeqCst);
        };
        let (result, ()) = tokio::join!(wait_before_retry(&context), cancel);
        assert!(result.is_err());
        cancelled.store(false, Ordering::SeqCst);
        context.deadline = Instant::now();
        assert!(wait_before_retry(&context).await.is_err());
        context.deadline = Instant::now() + Duration::from_secs(5);
        budget.try_acquire().unwrap();
        budget.try_acquire().unwrap();
        assert!(budget.try_acquire().is_err());
        assert!(wait_before_retry(&context).await.is_err());
    }
}
