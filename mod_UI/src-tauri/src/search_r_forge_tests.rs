use super::*;

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;
    use std::rc::Rc;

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
