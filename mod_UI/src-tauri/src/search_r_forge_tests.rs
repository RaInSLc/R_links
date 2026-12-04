use super::*;

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;
    use std::rc::Rc;

    #[tokio::test]
    async fn r_forge_cache_stop_boundary() {
        for warm in [false, true] {
            for reason in 0..5 {
                let settings = Settings::default();
                let client = build_client(&settings).unwrap();
                let cancelled = AtomicBool::new(reason == 0);
                let budget = RequestBudget::new(10);
                let timed_out = AtomicBool::new(reason == 2);
                let cache = RoundTextCache::new();
                let index = "Package: demo\nVersion: 1.0\n\n".to_string();
                if warm {
                    cache.r_forge_index.set(index.clone()).unwrap();
                }
                if reason == 4 {
                    for _ in 0..11 {
                        let _ = budget.try_acquire();
                    }
                }
                let mut logs = Vec::new();
                let mut context = SearchContext {
                    failure_kind: Default::default(),
                    log_emitter: None,
                    client: &client,
                    settings: &settings,
                    round_text: &cache,
                    cancelled: &cancelled,
                    budget: &budget,
                    timed_out: &timed_out,
                    logs: &mut logs,
                    deadline: if reason == 1 {
                        Instant::now() - Duration::from_secs(1)
                    } else {
                        Instant::now() + Duration::from_secs(10)
                    },
                    result_limit_reached: reason == 3,
                    github_rate_limited: false,
                };
                let package = crate::logic::parse_input_line("demo r-forge").unwrap();
                assert!(search_r_forge(&mut context, &package)
                    .await
                    .unwrap()
                    .is_none());
                assert_eq!(
                    cache.r_forge_index.get(),
                    if warm { Some(&index) } else { None }
                );
            }
        }
    }

    #[tokio::test]
    async fn r_forge_cache_wait_boundary() {
        for cancel in [false, true] {
            let settings = Settings::default();
            let client = build_client(&settings).unwrap();
            let cancelled = AtomicBool::new(false);
            let budget = RequestBudget::new(10);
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
                timed_out: &timed_out,
                logs: &mut logs,
                deadline: Instant::now() + Duration::from_millis(if cancel { 2000 } else { 20 }),
                result_limit_reached: false,
                github_rate_limited: false,
            };
            let package = crate::logic::parse_input_line("demo r-forge").unwrap();
            let mut initialize = Box::pin(
                cache
                    .r_forge_index
                    .get_or_try_init(std::future::pending::<Result<String, String>>),
            );
            {
                let wait = async {
                    tokio::task::yield_now().await;
                    search_r_forge(&mut context, &package).await
                };
                let cancel_later = async {
                    tokio::time::sleep(Duration::from_millis(20)).await;
                    if cancel {
                        cancelled.store(true, Ordering::SeqCst);
                    }
                    std::future::pending::<()>().await;
                };
                tokio::pin!(wait, cancel_later);
                tokio::select! {
                    biased;
                    _ = &mut initialize => panic!("初始化器不应完成"),
                    _ = &mut cancel_later => unreachable!(),
                    result = &mut wait => {
                        assert_eq!(result.unwrap_err(), if cancel { SEARCH_STOPPED_ERROR } else { "检索任务超时" });
                    }
                    _ = tokio::time::sleep(Duration::from_millis(500)) => panic!("R-Forge 等待未响应停止信号"),
                }
            }
            assert!(cache.r_forge_index.get().is_none());
            assert_eq!(budget.remaining(), 10);
            drop(initialize);
            cache
                .r_forge_index
                .set("Package: demo\nVersion: 1.0\n\n".to_string())
                .unwrap();
            cancelled.store(false, Ordering::SeqCst);
            context.deadline = Instant::now() + Duration::from_secs(1);
            assert!(search_r_forge(&mut context, &package)
                .await
                .unwrap()
                .is_some());
            assert_eq!(budget.remaining(), 10);
        }
    }

    #[tokio::test]
    async fn r_forge_index_is_fetched_once_per_search_round() {
        let calls = Rc::new(Cell::new(0usize));
        let calls_for_mock = calls.clone();
        MOCK_GET_TEXT.with(|mock| {
            *mock.borrow_mut() = Some(Box::new(move |url| {
                assert_eq!(url, R_FORGE_PACKAGES_URL);
                calls_for_mock.set(calls_for_mock.get() + 1);
                Ok(Some(
                    "Package: demo\nVersion: 1.0.0\n\nPackage: demo2\nVersion: 2.0.0\n\n".into(),
                ))
            }));
        });

        let settings = Settings::default();
        let client = build_client(&settings).unwrap();
        let cancelled = AtomicBool::new(false);
        let budget = RequestBudget::new(10);
        let timed_out = AtomicBool::new(false);
        let round_text = RoundTextCache::new();
        let deadline = Instant::now() + Duration::from_secs(10);
        let mut logs = Vec::new();
        let mut context = SearchContext {
            failure_kind: Default::default(),
            log_emitter: None,
            client: &client,
            settings: &settings,
            round_text: &round_text,
            cancelled: &cancelled,
            budget: &budget,
            deadline,
            timed_out: &timed_out,
            logs: &mut logs,
            result_limit_reached: false,
            github_rate_limited: false,
        };
        let first = PackageInput {
            raw: "demo r-forge".into(),
            name: "demo".into(),
            version: String::new(),
            source_hint: Some("r-forge".into()),
        };
        assert!(search_r_forge(&mut context, &first)
            .await
            .unwrap()
            .is_some());

        let mut logs2 = Vec::new();
        let mut context2 = SearchContext {
            failure_kind: Default::default(),
            log_emitter: None,
            client: &client,
            settings: &settings,
            round_text: &round_text,
            cancelled: &cancelled,
            budget: &budget,
            deadline,
            timed_out: &timed_out,
            logs: &mut logs2,
            result_limit_reached: false,
            github_rate_limited: false,
        };
        let second = PackageInput {
            raw: "demo2 r-forge".into(),
            name: "demo2".into(),
            version: String::new(),
            source_hint: Some("r-forge".into()),
        };
        assert!(search_r_forge(&mut context2, &second)
            .await
            .unwrap()
            .is_some());

        MOCK_GET_TEXT.with(|mock| *mock.borrow_mut() = None);
        assert_eq!(calls.get(), 1, "同一轮次内 R-Forge 索引只应下载一次");
        assert!(
            round_text
                .shared_cell(R_FORGE_PACKAGES_URL)
                .unwrap()
                .get()
                .is_none(),
            "不能保留第二份索引"
        );
        assert_eq!(round_text.text_budget.used(), 0);
        let index = round_text.r_forge_index.get().unwrap();
        assert_eq!(index.capacity(), index.len(), "独立索引压紧到有效载荷容量");
    }

    #[tokio::test]
    async fn r_forge_page_only_queries_r_forge_and_returns_its_version() {
        use crate::logic::parse_input_line;

        let mut logs = Vec::new();
        let cancelled = AtomicBool::new(false);
        let budget = RequestBudget::new(20);
        let timed_out = AtomicBool::new(false);
        let settings = Settings {
            full_search: true,
            ..Default::default()
        };
        let client = build_client(&settings).unwrap();
        let round_text = RoundTextCache::new();
        let mut context = SearchContext {
            failure_kind: Default::default(),
            log_emitter: None,
            client: &client,
            settings: &settings,
            round_text: &round_text,
            cancelled: &cancelled,
            budget: &budget,
            deadline: Instant::now() + Duration::from_secs(10),
            timed_out: &timed_out,
            logs: &mut logs,
            result_limit_reached: false,
            github_rate_limited: false,
        };
        let package = parse_input_line("https://rdrr.io/rforge/gradientForest/").unwrap();
        MOCK_GET_TEXT.with(|mock| {
            *mock.borrow_mut() = Some(Box::new(|url| {
                assert_eq!(url, R_FORGE_PACKAGES_URL);
                Ok(Some("Package: gradientForest\nVersion: 0.1-37\n\n".into()))
            }));
        });
        let mut results = Vec::new();
        search_one_package(&mut context, &mut results, &package, 0, 1).await;
        MOCK_GET_TEXT.with(|mock| *mock.borrow_mut() = None);
        assert_eq!(results.len(), 1);
        assert_eq!(results[0].source, "r-forge");
        assert_eq!(results[0].latest_version, "0.1-37");
    }
}
