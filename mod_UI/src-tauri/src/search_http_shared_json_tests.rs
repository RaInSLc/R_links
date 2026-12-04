use super::*;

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

    let settings = Settings {
        github_token: "test-token".into(),
        ..Default::default()
    };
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

#[tokio::test]
async fn json_cache_respects_stopped_contexts_without_poisoning_empty_cells() {
    for warm in [false, true] {
        for reason in 0..5 {
            let settings = Settings::default();
            let client = build_client(&settings).unwrap();
            let cancelled = AtomicBool::new(false);
            let budget = RequestBudget::new(10);
            let timed_out = AtomicBool::new(false);
            let cache = RoundTextCache::new();
            let url = "https://r-universe.dev/api/search?q=package:demo&limit=1";
            let cell = cache.json_cell(url).unwrap();
            let value = Some(serde_json::json!({"Package": "demo"}));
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
            let result = get_json(&mut context, url).await;
            assert_eq!(cell.get().is_some(), warm, "停止状态不能初始化缓存");
            assert_eq!(result.unwrap(), None, "停止状态不能返回缓存结果");
            assert_eq!(cell.get(), if warm { Some(&value) } else { None });
        }
    }
}

#[tokio::test]
async fn json_cache_waiter_observes_its_own_deadline() {
    let settings = Settings::default();
    let client = build_client(&settings).unwrap();
    let cancelled = AtomicBool::new(false);
    let budget = RequestBudget::new(10);
    let timed_out = AtomicBool::new(false);
    let cache = RoundTextCache::new();
    let url = "https://r-universe.dev/api/search?q=package:demo&limit=1";
    let cell = cache.json_cell(url).unwrap();
    let mut logs = Vec::new();
    let mut context = build_context(
        &client, &settings, &cancelled, &budget, &timed_out, &cache, &mut logs,
    );
    context.deadline = Instant::now() + Duration::from_millis(20);
    let initialize = cell.get_or_try_init(std::future::pending::<Result<Option<Value>, String>>);
    let wait = async {
        tokio::task::yield_now().await;
        get_json(&mut context, url).await
    };
    tokio::pin!(initialize);
    tokio::pin!(wait);
    tokio::select! {
        biased;
        _ = &mut initialize => panic!("初始化器不应完成"),
        result = &mut wait => assert_eq!(result.unwrap_err(), "检索任务超时"),
        _ = tokio::time::sleep(Duration::from_millis(300)) => panic!("等待共享结果未响应截止时间"),
    }
    assert!(cell.get().is_none());
    assert_eq!(budget.remaining(), 10);
}

#[tokio::test]
async fn anonymous_github_json_is_not_shared() {
    let calls = Rc::new(Cell::new(0usize));
    let counted = calls.clone();
    MOCK_GET_JSON.with(|mock| {
        *mock.borrow_mut() = Some(Box::new(move |_| {
            counted.set(counted.get() + 1);
            Ok(Some(serde_json::json!({"items": []})))
        }))
    });
    let settings = Settings::default();
    let client = build_client(&settings).unwrap();
    let cancelled = AtomicBool::new(false);
    let budget = RequestBudget::new(10);
    let timed_out = AtomicBool::new(false);
    let cache = RoundTextCache::new();
    let mut logs = Vec::new();
    let mut context = build_context(
        &client, &settings, &cancelled, &budget, &timed_out, &cache, &mut logs,
    );
    let url =
        "https://api.github.com/search/repositories?q=demo+language%3AR&sort=stars&per_page=10";
    get_json(&mut context, url).await.unwrap();
    get_json(&mut context, url).await.unwrap();
    MOCK_GET_JSON.with(|mock| *mock.borrow_mut() = None);
    assert_eq!(calls.get(), 2);
}
