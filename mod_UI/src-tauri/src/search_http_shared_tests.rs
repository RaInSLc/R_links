use super::*;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::Settings;
    use std::cell::Cell;
    use std::rc::Rc;
    use std::sync::atomic::AtomicBool;
    use std::sync::Arc;
    use std::time::{Duration, Instant};

    #[path = "../search_http_shared_json_tests.rs"]
    mod json_tests;

    fn build_context<'a>(
        client: &'a reqwest::Client,
        settings: &'a Settings,
        cancelled: &'a AtomicBool,
        budget: &'a RequestBudget,
        timed_out: &'a AtomicBool,
        round_text: &'a RoundTextCache,
        logs: &'a mut Vec<String>,
    ) -> SearchContext<'a> {
        SearchContext {
            failure_kind: Default::default(),
            log_emitter: None,
            client,
            settings,
            round_text,
            cancelled,
            budget,
            deadline: Instant::now() + Duration::from_secs(10),
            timed_out,
            logs,
            result_limit_reached: false,
            github_rate_limited: false,
        }
    }

    #[tokio::test]
    async fn github_branch_reuse_counts_only_fetches_and_retries_errors() {
        let calls = Rc::new(Cell::new(0));
        let count = calls.clone();
        MOCK_GET_TEXT.with(|mock| {
            *mock.borrow_mut() = Some(Box::new(move |url| {
                count.set(count.get() + 1);
                if url.contains("/HEAD/") {
                    return Ok(None);
                }
                if count.get() == 2 {
                    return Err("暂时失败".into());
                }
                Ok(Some("Package: demo\nVersion: 1.0\n".into()))
            }))
        });
        let settings = Settings {
            github_token: "test-token".into(),
            ..Default::default()
        };
        let client = build_client(&settings).unwrap();
        let cache = RoundTextCache::new();
        let cancelled = AtomicBool::new(false);
        let timed_out = AtomicBool::new(false);
        let budget = RequestBudget::new(100);
        let mut logs = Vec::new();
        let mut context = build_context(
            &client, &settings, &cancelled, &budget, &timed_out, &cache, &mut logs,
        );
        let mut used = 0;
        assert!(github_description_branches(
            &mut context,
            "owner/demo",
            &["HEAD", "master"],
            &mut used
        )
        .await
        .is_err());
        assert_eq!(used, 2);
        assert!(github_description_branches(
            &mut context,
            "owner/demo",
            &["HEAD", "master"],
            &mut used
        )
        .await
        .unwrap()
        .is_some());
        assert_eq!(used, 3);
        assert!(github_description_branches(
            &mut context,
            "owner/demo",
            &["HEAD", "master"],
            &mut used
        )
        .await
        .unwrap()
        .is_some());
        assert_eq!(used, 3);
        used = GITHUB_DESCRIPTION_STAGE_LIMIT;
        assert!(
            github_description_branches(&mut context, "other/demo", &["HEAD"], &mut used)
                .await
                .unwrap()
                .is_none()
        );
        MOCK_GET_TEXT.with(|mock| *mock.borrow_mut() = None);
        assert_eq!(calls.get(), 3);
    }

    #[tokio::test]
    async fn text_byte_limit_bypasses_without_caching_or_double_fetching() {
        let settings = Settings::default();
        let client = build_client(&settings).unwrap();
        let cancelled = AtomicBool::new(false);
        let budget = RequestBudget::new(10);
        let timed_out = AtomicBool::new(false);
        let mut cache = RoundTextCache::new();
        cache.text_budget = super::super::search_text_budget::TextBudget::new(0);
        let calls = Rc::new(Cell::new(0));
        let count = calls.clone();
        MOCK_GET_TEXT.with(|mock| {
            *mock.borrow_mut() = Some(Box::new(move |_| {
                count.set(count.get() + 1);
                Ok(Some("正常返回".into()))
            }))
        });
        let mut logs = Vec::new();
        let mut context = build_context(
            &client, &settings, &cancelled, &budget, &timed_out, &cache, &mut logs,
        );
        let url = "https://cloud.r-project.org/web/packages/demo/index.html";
        for _ in 0..2 {
            assert_eq!(
                get_text(&mut context, url).await.unwrap().as_deref(),
                Some("正常返回")
            );
        }
        MOCK_GET_TEXT.with(|mock| *mock.borrow_mut() = None);
        assert_eq!(calls.get(), 2);
        assert!(cache.shared_cell(url).unwrap().get().is_none());
        assert_eq!(cache.text_budget.used(), 0);
    }

    #[tokio::test]
    async fn same_round_reuses_successful_text() {
        let calls = Rc::new(Cell::new(0usize));
        let calls_for_mock = calls.clone();
        MOCK_GET_TEXT.with(|mock| {
            *mock.borrow_mut() = Some(Box::new(move |_| {
                calls_for_mock.set(calls_for_mock.get() + 1);
                Ok(Some("<html>shared</html>".to_string()))
            }));
        });

        let settings = Settings::default();
        let client = build_client(&settings).unwrap();
        let cancelled = AtomicBool::new(false);
        let budget = RequestBudget::new(10);
        let timed_out = AtomicBool::new(false);
        let round_text = RoundTextCache::new();
        let url = "https://cloud.r-project.org/web/packages/demo/index.html";

        let mut logs = Vec::new();
        let mut first = build_context(
            &client,
            &settings,
            &cancelled,
            &budget,
            &timed_out,
            &round_text,
            &mut logs,
        );
        let first_text = get_text(&mut first, url).await.unwrap();

        let mut logs2 = Vec::new();
        let mut second = build_context(
            &client,
            &settings,
            &cancelled,
            &budget,
            &timed_out,
            &round_text,
            &mut logs2,
        );
        let second_text = get_text(&mut second, url).await.unwrap();

        MOCK_GET_TEXT.with(|mock| *mock.borrow_mut() = None);
        assert_eq!(first_text, second_text);
        assert_eq!(calls.get(), 1, "同一轮次内相同 URL 只应请求一次");
    }

    #[tokio::test]
    async fn failed_text_request_is_not_cached_and_can_retry() {
        let calls = Rc::new(Cell::new(0usize));
        let calls_for_mock = calls.clone();
        MOCK_GET_TEXT.with(|mock| {
            *mock.borrow_mut() = Some(Box::new(move |_| {
                let attempt = calls_for_mock.get() + 1;
                calls_for_mock.set(attempt);
                if attempt == 1 {
                    Err("网络错误".to_string())
                } else {
                    Ok(Some("ok".to_string()))
                }
            }));
        });

        let settings = Settings::default();
        let client = build_client(&settings).unwrap();
        let cancelled = AtomicBool::new(false);
        let budget = RequestBudget::new(10);
        let timed_out = AtomicBool::new(false);
        let round_text = RoundTextCache::new();
        let url = "https://cloud.r-project.org/web/packages/demo/index.html";

        let mut logs = Vec::new();
        let mut first = build_context(
            &client,
            &settings,
            &cancelled,
            &budget,
            &timed_out,
            &round_text,
            &mut logs,
        );
        assert!(get_text(&mut first, url).await.is_err());

        let mut logs2 = Vec::new();
        let mut second = build_context(
            &client,
            &settings,
            &cancelled,
            &budget,
            &timed_out,
            &round_text,
            &mut logs2,
        );
        assert_eq!(
            get_text(&mut second, url).await.unwrap(),
            Some("ok".to_string())
        );

        MOCK_GET_TEXT.with(|mock| *mock.borrow_mut() = None);
        assert_eq!(calls.get(), 2, "失败的请求不应写入轮次缓存");
    }

    #[test]
    fn shared_text_cells_are_reused_and_bounded() {
        let cache = RoundTextCache::new();
        let first = cache.shared_cell("https://example.com/a").unwrap();
        let same = cache.shared_cell("https://example.com/a").unwrap();
        assert!(Arc::ptr_eq(&first, &same));

        let held: Vec<_> = (0..MAX_SHARED_TEXT_ENTRIES)
            .filter_map(|index| cache.shared_cell(&format!("https://example.com/fill-{index}")))
            .collect();
        assert!(cache.shared_cell("https://example.com/overflow").is_none());
        drop(held);
        assert!(cache.shared_cell("https://example.com/recovered").is_some());
        assert!(!Arc::ptr_eq(
            &first,
            &cache.text_cell("https://example.com/a", 64).unwrap()
        ));
    }

    #[test]
    fn dependency_text_cells_are_reused_and_bounded() {
        let cache = RoundTextCache::new();
        let index_url = "https://bioconductor.org/packages/release/bioc/src/contrib/PACKAGES";
        let first = cache.dependency_cell(index_url).unwrap();
        let same = cache.dependency_cell(index_url).unwrap();
        assert!(Arc::ptr_eq(&first, &same));

        let held: Vec<_> = (0..MAX_DEPENDENCY_TEXT_ENTRIES)
            .filter_map(|index| {
                cache.dependency_cell(&format!("https://bioconductor.org/fill-{index}"))
            })
            .collect();
        assert!(cache
            .dependency_cell("https://bioconductor.org/overflow")
            .is_none());
        drop(held);
        assert!(cache
            .dependency_cell("https://bioconductor.org/recovered")
            .is_some());
    }

    #[tokio::test]
    async fn text_cache_respects_stopped_contexts_without_initializing() {
        for warm in [false, true] {
            for reason in 0..5 {
                let settings = Settings::default();
                let client = build_client(&settings).unwrap();
                let cancelled = AtomicBool::new(false);
                let budget = RequestBudget::new(10);
                let timed_out = AtomicBool::new(false);
                let cache = RoundTextCache::new();
                let url = "https://cloud.r-project.org/web/packages/demo/index.html";
                let cell = cache.shared_cell(url).unwrap();
                let value = Some("shared".to_string());
                if warm {
                    cell.set(value.clone()).unwrap();
                }
                let mut logs = Vec::new();
                let mut context = build_context(
                    &client, &settings, &cancelled, &budget, &timed_out, &cache, &mut logs,
                );
                match reason {
                    0 => cancelled.store(true, std::sync::atomic::Ordering::SeqCst),
                    1 => context.deadline = Instant::now() - Duration::from_secs(1),
                    2 => timed_out.store(true, std::sync::atomic::Ordering::SeqCst),
                    3 => context.result_limit_reached = true,
                    _ => {
                        for _ in 0..11 {
                            let _ = budget.try_acquire();
                        }
                    }
                }
                assert_eq!(get_text(&mut context, url).await.unwrap(), None);
                assert_eq!(cell.get(), if warm { Some(&value) } else { None });
            }
        }
    }

    #[tokio::test]
    async fn text_cache_waiter_observes_deadline_and_cancellation() {
        for cancel in [false, true] {
            let settings = Settings::default();
            let client = build_client(&settings).unwrap();
            let cancelled = AtomicBool::new(false);
            let budget = RequestBudget::new(10);
            let timed_out = AtomicBool::new(false);
            let cache = RoundTextCache::new();
            let url = "https://cloud.r-project.org/web/packages/demo/index.html";
            let cell = cache.shared_cell(url).unwrap();
            let mut logs = Vec::new();
            let mut context = build_context(
                &client, &settings, &cancelled, &budget, &timed_out, &cache, &mut logs,
            );
            if !cancel {
                context.deadline = Instant::now() + Duration::from_millis(20);
            }
            let initialize =
                cell.get_or_try_init(std::future::pending::<Result<Option<String>, String>>);
            let wait = async {
                tokio::task::yield_now().await;
                get_text(&mut context, url).await
            };
            let cancel_later = async {
                tokio::time::sleep(Duration::from_millis(20)).await;
                if cancel {
                    cancelled.store(true, std::sync::atomic::Ordering::SeqCst);
                }
                std::future::pending::<()>().await;
            };
            tokio::pin!(initialize, wait, cancel_later);
            tokio::select! {
                biased;
                _ = &mut initialize => panic!("初始化器不应完成"),
                _ = &mut cancel_later => unreachable!(),
                result = &mut wait => {
                    let expected = if cancel { SEARCH_STOPPED_ERROR } else { "检索任务超时" };
                    assert_eq!(result.unwrap_err(), expected);
                }
                _ = tokio::time::sleep(Duration::from_millis(500)) => panic!("文本缓存等待未响应停止信号"),
            }
            assert!(cell.get().is_none());
            assert_eq!(budget.remaining(), 10);
            // 等待方退出后，初始化器仍持有单元；释放后应允许后续调用重试。
        }
    }
}
