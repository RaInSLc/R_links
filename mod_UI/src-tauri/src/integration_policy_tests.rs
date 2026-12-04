use super::*;

#[tokio::test]
async fn dependency_http_failure_then_local_retry_preserves_graph_contract() {
    use crate::search::{RequestBudget, RoundTextCache};
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let mirror = format!("http://{}", listener.local_addr().unwrap());
    let server = std::thread::spawn(move || {
        let mut paths = Vec::new();
        for status in [503, 200] {
            let (mut socket, _) = listener.accept().unwrap();
            socket
                .set_read_timeout(Some(Duration::from_secs(3)))
                .unwrap();
            let mut bytes = [0; 4096];
            let count = socket.read(&mut bytes).unwrap();
            paths.push(
                String::from_utf8_lossy(&bytes[..count])
                    .split_whitespace()
                    .nth(1)
                    .unwrap()
                    .to_string(),
            );
            let body = if status == 200 {
                "Package: root\nVersion: 2.0\n"
            } else {
                ""
            };
            write!(socket, "HTTP/1.1 {status} Fixture\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}", body.len()).unwrap();
        }
        paths
    });
    let settings = Settings {
        cran_mirror: mirror,
        use_cache: false,
        max_dependency_depth: 0,
        ..Default::default()
    };
    let client = reqwest::Client::builder().no_proxy().build().unwrap();
    let cancelled = AtomicBool::new(false);
    let budget = RequestBudget::new(10);
    let mut graph = crate::dependency::resolve_dependencies_inner(
        None,
        &client,
        &roots(),
        &settings,
        &cancelled,
        &budget,
        Instant::now() + Duration::from_secs(5),
        &RoundTextCache::new(),
    )
    .await
    .unwrap();
    assert_eq!(graph.nodes[0].status, "unresolved");
    assert!(graph.nodes[0].reason.contains("503"));
    let mut completed = graph.nodes[0].clone();
    completed.package = "completed".into();
    completed.status = "resolved".into();
    completed.version = "1.0".into();
    graph.nodes.push(completed.clone());
    graph.roots = vec!["root".into(), "completed".into()];
    graph.nodes[0].root_packages = graph.roots.clone();
    graph.edges.push(crate::models::DependencyEdge {
        from: "completed".into(),
        to: "root".into(),
        relation: "Imports".into(),
        strength: "heavy".into(),
        depth: 1,
    });
    let original = graph.clone();
    let retry = crate::dependency_retry::retry_roots(&graph);
    assert_eq!(retry.len(), 1);
    let recovered = crate::dependency::resolve_dependencies_inner(
        None,
        &client,
        &retry,
        &settings,
        &cancelled,
        &budget,
        Instant::now() + Duration::from_secs(5),
        &RoundTextCache::new(),
    )
    .await
    .unwrap();
    let merged = crate::dependency_retry::merge_retry(graph, recovered);
    assert_eq!(merged.roots, original.roots);
    assert_eq!(merged.edges, original.edges);
    assert_eq!(merged.edges.len(), 1, "必须验证非空边，避免空集合断言");
    assert_eq!(merged.nodes[0].root_packages.len(), 2);
    assert_eq!(
        merged.nodes[0].root_packages,
        original.nodes[0].root_packages
    );
    assert_eq!(merged.nodes[0].status, "resolved");
    assert_eq!(merged.nodes[0].version, "2.0");
    assert_eq!(merged.nodes[1], completed);
    assert_eq!(budget.remaining(), 8);
    assert_eq!(
        server.join().unwrap(),
        vec!["/web/packages/root/DESCRIPTION"; 2]
    );
    println!("EVIDENCE dependency http503=unresolved reason503=true retry_targets=1 recovered=2.0 completed_preserved=true roots=2 edges=1 memberships=2 preserved=true requests=2 remaining=8");
}

#[tokio::test]
async fn concurrent_limits_do_not_share_or_poison_each_other() {
    use crate::search::{get_text_counted, RequestBudget, RoundTextCache, SearchContext};
    let fixture = Fixture::new(1, Duration::from_millis(30));
    let client = reqwest::Client::builder().no_proxy().build().unwrap();
    let settings = Settings {
        cran_mirror: fixture.url.clone(),
        ..Default::default()
    };
    let cache = RoundTextCache::new();
    let budget = RequestBudget::new(10);
    let cancelled = AtomicBool::new(false);
    let timed_out = AtomicBool::new(false);
    let url = format!("{}/web/packages/root/DESCRIPTION", fixture.url);
    let request = |limit| {
        let (client, settings, cache, budget, cancelled, timed_out, url) = (
            &client, &settings, &cache, &budget, &cancelled, &timed_out, &url,
        );
        async move {
            let mut logs = Vec::new();
            let mut count = 0;
            let mut context = SearchContext {
                failure_kind: Default::default(),
                log_emitter: None,
                client,
                settings,
                round_text: cache,
                budget,
                cancelled,
                timed_out,
                deadline: Instant::now() + Duration::from_secs(5),
                logs: &mut logs,
                github_rate_limited: false,
                result_limit_reached: false,
            };
            let result = get_text_counted(&mut context, url, limit, &mut count).await;
            (result, count)
        }
    };
    let (small, large, waiter) = tokio::join!(request(1), request(4096), request(4096));
    assert!(small.0.is_err());
    assert!(large.0.unwrap().is_some());
    assert!(waiter.0.unwrap().is_some());
    assert_eq!((small.1, large.1), (1, 1));
    assert_eq!(fixture.requests.load(Ordering::SeqCst), 2);
    assert_eq!(budget.remaining(), 8);
    assert_eq!(waiter.1, 0);
    assert_eq!(cache.cache_waits.load(Ordering::SeqCst), 1);
    assert!(cache.text_cell(&url, 1).unwrap().get().is_none());
    assert!(cache.text_cell(&url, 4096).unwrap().get().is_some());
}

#[tokio::test]
async fn actual_http_failure_records_typed_reason_without_message_matching() {
    use crate::search::{FailureKind, RequestBudget, RoundTextCache, SearchContext};
    let fixture = Fixture::new(1, Duration::ZERO);
    let client = reqwest::Client::builder().no_proxy().build().unwrap();
    let settings = Settings {
        cran_mirror: fixture.url.clone(),
        ..Default::default()
    };
    let cache = RoundTextCache::new();
    let budget = RequestBudget::new(10);
    let cancelled = AtomicBool::new(false);
    let timed_out = AtomicBool::new(false);
    let mut logs = Vec::new();
    let mut context = SearchContext {
        failure_kind: Default::default(),
        log_emitter: None,
        client: &client,
        settings: &settings,
        round_text: &cache,
        budget: &budget,
        cancelled: &cancelled,
        timed_out: &timed_out,
        deadline: Instant::now() + Duration::from_secs(5),
        logs: &mut logs,
        github_rate_limited: false,
        result_limit_reached: false,
    };
    let mut count = 0;
    let url = format!("{}/web/packages/root/DESCRIPTION", fixture.url);
    assert!(
        crate::search::get_text_counted(&mut context, &url, 1, &mut count)
            .await
            .is_err()
    );
    assert_eq!(context.take_failure(), Some(FailureKind::SizeLimit));
    assert_eq!(context.take_failure(), None);
    assert!(
        crate::search::get_text_counted(&mut context, &url, 4096, &mut count)
            .await
            .unwrap()
            .is_some()
    );
    assert_eq!(context.take_failure(), None);
    assert_eq!(count, 2);
}

#[tokio::test]
async fn failed_initializer_hands_retry_to_waiter_with_its_own_typed_reason() {
    use crate::search::{
        get_text_counted, FailureKind, RequestBudget, RoundTextCache, SearchContext,
    };
    let fixture = Fixture::new(1, Duration::from_millis(20));
    let client = reqwest::Client::builder().no_proxy().build().unwrap();
    let settings = Settings {
        cran_mirror: fixture.url.clone(),
        ..Default::default()
    };
    let cache = RoundTextCache::new();
    let budget = RequestBudget::new(10);
    let cancelled = AtomicBool::new(false);
    let timed_out = AtomicBool::new(false);
    let url = format!("{}/web/packages/root/DESCRIPTION", fixture.url);
    let request = |limit| {
        let (client, settings, cache, budget, cancelled, timed_out, url) = (
            &client, &settings, &cache, &budget, &cancelled, &timed_out, &url,
        );
        async move {
            let mut logs = Vec::new();
            let mut count = 0;
            let mut context = SearchContext {
                failure_kind: Default::default(),
                log_emitter: None,
                client,
                settings,
                round_text: cache,
                budget,
                cancelled,
                timed_out,
                deadline: Instant::now() + Duration::from_secs(5),
                logs: &mut logs,
                github_rate_limited: false,
                result_limit_reached: false,
            };
            let result = get_text_counted(&mut context, url, limit, &mut count).await;
            (result, context.take_failure(), count)
        }
    };
    let (initializer, waiter) = tokio::join!(request(1), request(1));
    for (result, reason, count) in [initializer, waiter] {
        assert!(result.is_err());
        assert_eq!(reason, Some(FailureKind::SizeLimit));
        assert_eq!(count, 1, "失败不共享；等待者获得初始化权并执行自身请求");
    }
    assert!(cache.text_cell(&url, 1).unwrap().get().is_none());
    assert_eq!(fixture.requests.load(Ordering::SeqCst), 2);
    assert_eq!(cache.cache_waits.load(Ordering::SeqCst), 0);
    let (result, reason, count) = request(4096).await;
    assert!(result.unwrap().is_some());
    assert_eq!(reason, None);
    assert_eq!(count, 1);
    assert_eq!(budget.remaining(), 7);
    println!("EVIDENCE failed_initializer=SizeLimit waiter=SizeLimit requests=3 remaining=7 recovered=true failed_cell_uninitialized=true");
}
