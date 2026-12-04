use crate::models::{SearchResult, Settings};
#[path = "integration_performance_tests.rs"]
mod performance_tests;
#[path = "integration_policy_tests.rs"]
mod policy_tests;
use std::io::{Read, Write};
use std::net::TcpListener;
use std::sync::{
    atomic::{AtomicBool, AtomicUsize, Ordering},
    Arc,
};
use std::time::{Duration, Instant};

// 本地 HTTP 固定数据，不访问外部镜像，也不读取用户缓存。
#[tokio::test]
async fn text_policy_limits_are_isolated_in_both_orders() {
    use crate::search::{get_text_counted, RequestBudget, RoundTextCache, SearchContext};
    let fixture = Fixture::new(1, Duration::from_millis(1));
    let client = reqwest::Client::builder().no_proxy().build().unwrap();
    let settings = Settings {
        cran_mirror: fixture.url.clone(),
        ..Default::default()
    };
    let cancelled = AtomicBool::new(false);
    let url = format!("{}/web/packages/root/DESCRIPTION", fixture.url);
    for limits in [[4096, 1], [1, 4096]] {
        let cache = RoundTextCache::new();
        let budget = RequestBudget::new(20);
        let mut logs = Vec::new();
        let mut context = SearchContext {
            failure_kind: Default::default(),
            log_emitter: None,
            client: &client,
            settings: &settings,
            round_text: &cache,
            cancelled: &cancelled,
            budget: &budget,
            github_rate_limited: false,
            result_limit_reached: false,
            timed_out: &AtomicBool::new(false),
            deadline: Instant::now() + Duration::from_secs(5),
            logs: &mut logs,
        };
        let mut requests = 0;
        for limit in limits {
            let result = get_text_counted(&mut context, &url, limit, &mut requests).await;
            if limit == 1 {
                assert!(result.is_err());
            } else {
                assert!(result.unwrap().is_some());
            }
        }
        assert_eq!(requests, 2);
        assert!(get_text_counted(&mut context, &url, 4096, &mut requests)
            .await
            .unwrap()
            .is_some());
        assert_eq!(requests, 2);
        assert_eq!(budget.remaining(), 18);
        assert_eq!(cache.cache_hits.load(Ordering::SeqCst), 1);
    }
    assert_eq!(fixture.requests.load(Ordering::SeqCst), 4);
}

struct Fixture {
    url: String,
    stop: Arc<AtomicBool>,
    peak: Arc<AtomicUsize>,
    requests: Arc<AtomicUsize>,
    thread: Option<std::thread::JoinHandle<()>>,
}
impl Fixture {
    fn new(width: usize, delay: Duration) -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("http://{}", listener.local_addr().unwrap());
        listener.set_nonblocking(true).unwrap();
        let stop = Arc::new(AtomicBool::new(false));
        let peak = Arc::new(AtomicUsize::new(0));
        let requests = Arc::new(AtomicUsize::new(0));
        let active = Arc::new(AtomicUsize::new(0));
        let (stop_clone, peak_clone, requests_clone) =
            (stop.clone(), peak.clone(), requests.clone());
        let thread = std::thread::spawn(move || {
            let mut workers = Vec::new();
            while !stop_clone.load(Ordering::SeqCst) {
                if let Ok((mut stream, _)) = listener.accept() {
                    let (active, peak, requests) =
                        (active.clone(), peak_clone.clone(), requests_clone.clone());
                    workers.push(std::thread::spawn(move || {
                        // Windows 接收的 socket 可能继承监听器的非阻塞状态。
                        stream.set_nonblocking(false).unwrap();
                        stream
                            .set_read_timeout(Some(Duration::from_secs(2)))
                            .unwrap();
                        let mut buffer = [0; 4096];
                        let mut count = 0;
                        while !buffer[..count].windows(4).any(|part| part == b"\r\n\r\n") {
                            assert!(count < buffer.len(), "fixture 请求头超过上限");
                            let read = stream
                                .read(&mut buffer[count..])
                                .expect("fixture 请求读取失败");
                            assert!(read > 0, "fixture 请求头未完整读取即关闭连接");
                            count += read;
                        }
                        let request = String::from_utf8_lossy(&buffer[..count]);
                        let concurrent = active.fetch_add(1, Ordering::SeqCst) + 1;
                        peak.fetch_max(concurrent, Ordering::SeqCst);
                        requests.fetch_add(1, Ordering::SeqCst);
                        let path = request.split_whitespace().nth(1).unwrap_or("");
                        let name = path
                            .trim_end_matches("/DESCRIPTION")
                            .rsplit('/')
                            .next()
                            .unwrap_or("root");
                        let deps = if name == "root" {
                            format!(
                                "Imports: {}\n",
                                (0..width)
                                    .map(|i| format!("dep{i}"))
                                    .collect::<Vec<_>>()
                                    .join(", ")
                            )
                        } else {
                            String::new()
                        };
                        let body = format!("Package: {name}\nVersion: 1.0\n{deps}");
                        let response = format!(
                            "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                            body.len()
                        );
                        let _ = stream.write_all(response.as_bytes());
                        std::thread::sleep(delay);
                        let _ = stream.write_all(body.as_bytes());
                        active.fetch_sub(1, Ordering::SeqCst);
                    }));
                } else {
                    std::thread::sleep(Duration::from_millis(1));
                }
            }
            for worker in workers {
                worker.join().unwrap();
            }
        });
        Self {
            url,
            stop,
            peak,
            requests,
            thread: Some(thread),
        }
    }
}
impl Drop for Fixture {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::SeqCst);
        self.thread.take().unwrap().join().unwrap();
    }
}
fn roots() -> Vec<SearchResult> {
    vec![SearchResult {
        package: "root".into(),
        real_name: "root".into(),
        latest_version: "1.0".into(),
        source: "cran".into(),
        found: true,
        ..Default::default()
    }]
}

#[tokio::test]
async fn generic_requests_hold_host_permit_through_slow_body() {
    let fixture = Fixture::new(0, Duration::from_millis(50));
    let settings = Settings::default();
    let client = reqwest::Client::builder().no_proxy().build().unwrap();
    let cache = crate::search::RoundTextCache::new();
    let cancelled = AtomicBool::new(false);
    let timed_out = AtomicBool::new(false);
    let budget = crate::search::RequestBudget::new(20);
    let futures = (0..12).map(|_| {
        let (client, settings, cache, cancelled, timed_out, budget, url) = (
            &client,
            &settings,
            &cache,
            &cancelled,
            &timed_out,
            &budget,
            fixture.url.clone(),
        );
        async move {
            let mut logs = Vec::new();
            let context = crate::search::SearchContext {
                failure_kind: Default::default(),
                log_emitter: None,
                client,
                settings,
                round_text: cache,
                cancelled,
                budget,
                timed_out,
                logs: &mut logs,
                deadline: Instant::now() + Duration::from_secs(3),
                result_limit_reached: false,
                github_rate_limited: false,
            };
            let response = crate::search::send_request(&context, client.get(&url))
                .await
                .unwrap();
            crate::search::read_limited_text(
                response,
                1024,
                cancelled,
                budget,
                context.deadline,
                None,
            )
            .await
            .unwrap();
        }
    });
    futures_util::future::join_all(futures).await;
    assert_eq!(fixture.requests.load(Ordering::SeqCst), 12);
    assert!(fixture.peak.load(Ordering::SeqCst) <= crate::search::MAX_HOST_IN_FLIGHT_REQUESTS);
}

#[tokio::test]
async fn counted_text_cache_debits_only_actual_http_requests() {
    let fixture = Fixture::new(0, Duration::ZERO);
    let settings = Settings {
        cran_mirror: fixture.url.clone(),
        ..Default::default()
    };
    let client = reqwest::Client::builder().no_proxy().build().unwrap();
    let cache = crate::search::RoundTextCache::new();
    let cancelled = AtomicBool::new(false);
    let timed_out = AtomicBool::new(false);
    let budget = crate::search::RequestBudget::new(10);
    let mut logs = Vec::new();
    let mut context = crate::search::SearchContext {
        failure_kind: Default::default(),
        log_emitter: None,
        client: &client,
        settings: &settings,
        round_text: &cache,
        cancelled: &cancelled,
        budget: &budget,
        timed_out: &timed_out,
        logs: &mut logs,
        deadline: Instant::now() + Duration::from_secs(2),
        result_limit_reached: false,
        github_rate_limited: false,
    };
    let mut count = 0;
    let url = format!("{}/web/packages/root/DESCRIPTION", fixture.url);
    for _ in 0..2 {
        assert!(crate::search::get_text_counted(
            &mut context,
            &url,
            crate::limits::MAX_DESCRIPTION_BYTES,
            &mut count
        )
        .await
        .unwrap()
        .unwrap()
        .contains("Package: root"));
    }
    assert_eq!(count, 1);
    assert_eq!(fixture.requests.load(Ordering::SeqCst), 1);
    assert_eq!(budget.remaining(), 9);
}

#[tokio::test]
async fn dependency_byte_admission_tracks_real_requests_and_releases_on_stop() {
    for mode in 0..4 {
        let fixture = Fixture::new(0, Duration::from_millis(if mode >= 2 { 150 } else { 0 }));
        let settings = Settings {
            cran_mirror: fixture.url.clone(),
            max_dependency_depth: 1,
            ..Default::default()
        };
        let client = reqwest::Client::builder().no_proxy().build().unwrap();
        let mut cache = crate::search::RoundTextCache::new();
        if mode == 0 {
            cache.dependency_budget = crate::search::TextBudget::new(0);
        }
        let budget = crate::search::RequestBudget::new(20);
        let cancelled = AtomicBool::new(false);
        let root_results = roots();
        let resolve = crate::dependency::resolve_dependencies_inner(
            None,
            &client,
            &root_results,
            &settings,
            &cancelled,
            &budget,
            Instant::now() + Duration::from_millis(if mode == 3 { 40 } else { 2000 }),
            &cache,
        );
        let stop = async {
            tokio::time::sleep(Duration::from_millis(40)).await;
            if mode == 2 {
                cancelled.store(true, Ordering::SeqCst);
            }
        };
        let (result, _) = tokio::join!(resolve, stop);
        if mode < 2 {
            assert_eq!(result.unwrap().nodes[0].status, "resolved");
        }
        let url = format!("{}/web/packages/root/DESCRIPTION", fixture.url);
        let cell = cache.dependency_cell(&url).unwrap();
        if mode >= 2 {
            assert!(cell.get().is_none());
            assert_eq!(
                cache.dependency_budget.used(),
                0,
                "取消/截止时间必须释放预留"
            );
        } else if mode == 0 {
            assert!(cell.get().is_none());
            assert_eq!(cache.dependency_budget.used(), 0);
        } else {
            let retained = cell.get().unwrap().as_ref().unwrap().capacity();
            assert_eq!(cache.dependency_budget.used(), retained);
        }
        cancelled.store(false, Ordering::SeqCst);
        let recovered = crate::dependency::resolve_dependencies_inner(
            None,
            &client,
            &roots(),
            &settings,
            &cancelled,
            &budget,
            Instant::now() + Duration::from_secs(2),
            &cache,
        )
        .await
        .unwrap();
        assert_eq!(recovered.nodes[0].status, "resolved");
        let expected = if mode == 1 { 1 } else { 2 };
        assert_eq!(fixture.requests.load(Ordering::SeqCst), expected);
        assert_eq!(budget.remaining(), 20 - expected);
    }
}

#[tokio::test]
async fn dependency_requests_respect_host_limit() {
    let fixture = Fixture::new(12, Duration::from_millis(50));
    let settings = Settings {
        cran_mirror: fixture.url.clone(),
        use_cache: false,
        search_concurrency: 12,
        max_dependency_nodes: 20,
        max_dependency_depth: 1,
        ..Default::default()
    };
    let budget = crate::search::RequestBudget::new(100);
    let roots: Vec<_> = (0..12)
        .map(|index| SearchResult {
            package: format!("dep{index}"),
            real_name: format!("dep{index}"),
            latest_version: "1.0".into(),
            source: "cran".into(),
            found: true,
            ..Default::default()
        })
        .collect();
    let graph = crate::dependency::resolve_dependencies_inner(
        None,
        &reqwest::Client::builder().no_proxy().build().unwrap(),
        &roots,
        &settings,
        &AtomicBool::new(false),
        &budget,
        Instant::now() + Duration::from_secs(10),
        &crate::search::RoundTextCache::new(),
    )
    .await
    .unwrap();
    let peak = fixture.peak.load(Ordering::SeqCst);
    assert_eq!(graph.nodes.len(), 12);
    assert_eq!(fixture.requests.load(Ordering::SeqCst), 12);
    assert_eq!(budget.remaining(), 88);
    assert!(
        peak <= crate::search::MAX_HOST_IN_FLIGHT_REQUESTS,
        "主机并发峰值为 {peak}"
    );
}
