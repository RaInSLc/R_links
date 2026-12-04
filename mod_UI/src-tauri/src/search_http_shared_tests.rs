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

    #[tokio::test]
    async fn same_round_reuses_unauthorized_json() {
        let calls = Rc::new(Cell::new(0usize));
        let calls_for_mock = calls.clone();
        MOCK_GET_JSON.with(|mock| {
            *mock.borrow_mut() = Some(Box::new(move |_| {
                calls_for_mock.set(calls_for_mock.get() + 1);
                Ok(Some(serde_json::json!({"package": "demo"})))
            }));
        });

        let settings = Settings::default();
        let client = build_client(&settings).unwrap();
        let cancelled = AtomicBool::new(false);
        let budget = RequestBudget::new(10);
        let timed_out = AtomicBool::new(false);
        let round_text = RoundTextCache::new();
        let url = "https://r-universe.dev/api/search?q=package%3Ademo&limit=1";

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
        let first_value = get_json(&mut first, url).await.unwrap();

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
        let second_value = get_json(&mut second, url).await.unwrap();

        MOCK_GET_JSON.with(|mock| *mock.borrow_mut() = None);
        assert_eq!(first_value, second_value);
        assert_eq!(calls.get(), 1, "同一轮次内无鉴权 JSON URL 只应请求一次");
    }

    #[tokio::test]
    async fn failed_json_request_is_not_cached_and_can_retry() {
        let calls = Rc::new(Cell::new(0usize));
        let calls_for_mock = calls.clone();
        MOCK_GET_JSON.with(|mock| {
            *mock.borrow_mut() = Some(Box::new(move |_| {
                let attempt = calls_for_mock.get() + 1;
                calls_for_mock.set(attempt);
                if attempt == 1 {
                    Err("网络错误".to_string())
                } else {
                    Ok(Some(serde_json::json!({"ok": true})))
                }
            }));
        });

        let settings = Settings::default();
        let client = build_client(&settings).unwrap();
        let cancelled = AtomicBool::new(false);
        let budget = RequestBudget::new(10);
        let timed_out = AtomicBool::new(false);
        let round_text = RoundTextCache::new();
        let url = "https://r-universe.dev/api/search?q=package%3Ademo&limit=1";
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
        assert!(get_json(&mut first, url).await.is_err());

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
        assert!(get_json(&mut second, url).await.is_ok());

        MOCK_GET_JSON.with(|mock| *mock.borrow_mut() = None);
        assert_eq!(calls.get(), 2, "失败的 JSON 请求不应写入轮次缓存");
    }

    #[tokio::test]
    async fn authorized_github_json_is_not_shared() {
        let calls = Rc::new(Cell::new(0usize));
        let calls_for_mock = calls.clone();
        MOCK_GET_JSON.with(|mock| {
            *mock.borrow_mut() = Some(Box::new(move |_| {
                calls_for_mock.set(calls_for_mock.get() + 1);
                Ok(Some(serde_json::json!({"items": []})))
            }));
        });

        let mut settings = Settings::default();
        settings.github_token = "test-token".to_string();
        let client = build_client(&settings).unwrap();
        let cancelled = AtomicBool::new(false);
        let budget = RequestBudget::new(10);
        let timed_out = AtomicBool::new(false);
        let round_text = RoundTextCache::new();
        let url =
            "https://api.github.com/search/repositories?q=demo+language%3AR&sort=stars&per_page=10";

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
        get_json(&mut first, url).await.unwrap();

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
        get_json(&mut second, url).await.unwrap();

        MOCK_GET_JSON.with(|mock| *mock.borrow_mut() = None);
        assert_eq!(
            calls.get(),
            2,
            "带 Token 的 GitHub API 请求不得共享 JSON 缓存"
        );
    }

    #[test]
    fn shared_text_cells_are_reused_and_bounded() {
        let cache = RoundTextCache::new();
        let first = cache.shared_cell("https://example.com/a").unwrap();
        let same = cache.shared_cell("https://example.com/a").unwrap();
        assert!(Arc::ptr_eq(&first, &same));

        for index in 0..MAX_SHARED_TEXT_ENTRIES {
            let _ = cache.shared_cell(&format!("https://example.com/fill-{index}"));
        }
        assert!(cache.shared_cell("https://example.com/overflow").is_none());
    }

    #[test]
    fn dependency_text_cells_are_reused_and_bounded() {
        let cache = RoundTextCache::new();
        let index_url = "https://bioconductor.org/packages/release/bioc/src/contrib/PACKAGES";
        let first = cache.dependency_cell(index_url).unwrap();
        let same = cache.dependency_cell(index_url).unwrap();
        assert!(Arc::ptr_eq(&first, &same));

        for index in 0..MAX_DEPENDENCY_TEXT_ENTRIES {
            let _ = cache.dependency_cell(&format!("https://bioconductor.org/fill-{index}"));
        }
        assert!(cache
            .dependency_cell("https://bioconductor.org/overflow")
            .is_none());
    }
}
