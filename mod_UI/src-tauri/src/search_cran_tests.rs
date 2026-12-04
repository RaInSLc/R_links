use super::*;

#[tokio::test]
async fn 当前版本不匹配时继续查找archive() {
    let mut logs = Vec::new();
    let cancelled = AtomicBool::new(false);
    let budget = RequestBudget::new(10);
    let timed_out = AtomicBool::new(false);
    let settings = Settings::default();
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
    let package = PackageInput {
        raw: "demo 1.0".into(),
        name: "demo".into(),
        version: "1.0".into(),
        source_hint: Some("cran".into()),
    };
    MOCK_GET_TEXT.with(|mock| {
        *mock.borrow_mut() = Some(Box::new(|url| {
            if url.contains("index.html") {
                Ok(Some("<td>Version:</td><td>2.0.0</td>".into()))
            } else {
                Ok(Some(
                    "<a href=\"demo_1.0.5.tar.gz\">demo_1.0.5.tar.gz</a>".into(),
                ))
            }
        }))
    });
    let result = search_cran(&mut context, &package).await.unwrap().unwrap();
    MOCK_GET_TEXT.with(|mock| *mock.borrow_mut() = None);
    assert_eq!(result.latest_version, "1.0.5");
    assert!(result.repository.ends_with("demo_1.0.5.tar.gz"));
}
