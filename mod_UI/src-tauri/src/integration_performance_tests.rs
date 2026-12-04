use super::*;

#[test]
#[ignore = "显式运行共享缓存容量观测，分配约百 MiB 数据"]
fn baseline_round_cache_bytes() {
    use crate::search::{RoundTextCache, MAX_SHARED_TEXT_ENTRIES, MAX_TEXT_RESPONSE_BYTES};
    use crate::search::{MAX_DEPENDENCY_TEXT_ENTRIES, MAX_JSON_RESPONSE_BYTES};
    let cache = RoundTextCache::new();
    let mut text_capacity = 0;
    let mut payload_bytes = 0;
    let mut witnesses = Vec::new();
    let mut dependency_witnesses = Vec::new();
    for (limit, size, dependency) in [
        (MAX_SHARED_TEXT_ENTRIES, MAX_TEXT_RESPONSE_BYTES, false),
        (
            MAX_DEPENDENCY_TEXT_ENTRIES,
            crate::limits::MAX_DEPENDENCY_METADATA_BYTES,
            true,
        ),
    ] {
        for i in 0..limit {
            let url = format!("https://fixture.invalid/{i}");
            let text = "x".repeat(size);
            payload_bytes += text.len();
            text_capacity += text.capacity();
            if dependency {
                let cell = cache.dependency_cell(&url).unwrap();
                cell.set(Some(Arc::new(text))).unwrap();
                assert!(Arc::ptr_eq(&cell, &cache.dependency_cell(&url).unwrap()));
                let shared = cell.get().unwrap().as_ref().unwrap();
                let waiter = shared.clone();
                assert!(Arc::ptr_eq(shared, &waiter));
                dependency_witnesses.push((Arc::downgrade(&cell), Arc::downgrade(shared)));
            } else {
                let cell = cache.shared_cell(&url).unwrap();
                cell.set(Some(text)).unwrap();
                assert!(Arc::ptr_eq(&cell, &cache.shared_cell(&url).unwrap()));
                witnesses.push(Arc::downgrade(&cell));
            }
        }
        let overflow = "https://fixture.invalid/overflow";
        assert!(if dependency {
            cache.dependency_cell(overflow).is_none()
        } else {
            cache.shared_cell(overflow).is_none()
        });
    }
    let index = "x".repeat(MAX_TEXT_RESPONSE_BYTES);
    payload_bytes += index.len();
    text_capacity += index.capacity();
    cache.r_forge_index.set(index).unwrap();
    let index_witness = Arc::downgrade(&cache.r_forge_index);

    // 数字数组揭示解析后 Value 容量与线上的 JSON 字节数并非同一指标。
    let wire = format!("[{}0]", "0,".repeat(32767));
    assert!(wire.len() < MAX_JSON_RESPONSE_BYTES);
    let mut json_capacity = 0;
    let mut json_witnesses = Vec::new();
    for i in 0..MAX_SHARED_TEXT_ENTRIES {
        let url = format!("https://fixture.invalid/json/{i}");
        let cell = cache.json_cell(&url).unwrap();
        let value: serde_json::Value = serde_json::from_str(&wire).unwrap();
        let serde_json::Value::Array(values) = &value else {
            panic!("应为数组")
        };
        assert_eq!(values.len(), 32768);
        json_capacity += values.capacity() * std::mem::size_of::<serde_json::Value>();
        cell.set(Some(value)).unwrap();
        assert!(Arc::ptr_eq(&cell, &cache.json_cell(&url).unwrap()));
        json_witnesses.push(Arc::downgrade(&cell));
    }
    assert!(cache
        .json_cell("https://fixture.invalid/json/overflow")
        .is_none());
    assert_eq!(payload_bytes, 80 * 1024 * 1024 + MAX_TEXT_RESPONSE_BYTES);
    assert!(text_capacity >= payload_bytes);
    assert!(json_capacity > wire.len() * MAX_SHARED_TEXT_ENTRIES);
    println!(
        "BENCH round_cache text_payload_bytes={payload_bytes} text_capacity_bytes={text_capacity} json_wire_bytes={} json_array_capacity_bytes={json_capacity}",
        wire.len() * MAX_SHARED_TEXT_ENTRIES,
    );
    drop(cache);
    assert!(witnesses.iter().all(|cell| cell.upgrade().is_none()));
    assert!(dependency_witnesses
        .iter()
        .all(|(cell, text)| cell.upgrade().is_none() && text.upgrade().is_none()));
    assert!(json_witnesses.iter().all(|cell| cell.upgrade().is_none()));
    assert!(index_witness.upgrade().is_none());
}

#[tokio::test]
#[ignore = "集成性能基准，CI 单独执行"]
async fn baseline_wide_dependencies() {
    let fixture = Fixture::new(120, Duration::from_millis(5));
    let settings = Settings {
        cran_mirror: fixture.url.clone(),
        use_cache: false,
        search_concurrency: 6,
        max_dependency_nodes: 100,
        max_dependency_depth: 2,
        ..Default::default()
    };
    let start = Instant::now();
    let round_text = crate::search::RoundTextCache::new();
    let budget = crate::search::RequestBudget::new(200);
    let graph = crate::dependency::resolve_dependencies_inner(
        None,
        &reqwest::Client::builder().no_proxy().build().unwrap(),
        &roots(),
        &settings,
        &AtomicBool::new(false),
        &budget,
        start + Duration::from_secs(30),
        &round_text,
    )
    .await
    .unwrap();
    assert_eq!(graph.nodes.len(), 100);
    assert_eq!(graph.edges.len(), 99);
    assert!(fixture.peak.load(Ordering::SeqCst) <= crate::search::MAX_HOST_IN_FLIGHT_REQUESTS);
    assert_eq!(fixture.requests.load(Ordering::SeqCst), 100);
    assert_eq!(budget.remaining(), 100, "每次实际请求只应扣减一次预算");
    let resolved = graph
        .nodes
        .iter()
        .filter(|node| node.status == "resolved")
        .count();
    assert_eq!(resolved, 100, "本地固定元数据必须全部解析成功");
    println!(
        "BENCH wide nodes=100 requests=100 budget_remaining=100 resolved={resolved} peak={} elapsed_ms={}",
        fixture.peak.load(Ordering::SeqCst),
        start.elapsed().as_millis()
    );
}

#[tokio::test]
#[ignore = "集成性能基准，CI 单独执行"]
async fn baseline_slow_network_deadline() {
    let fixture = Fixture::new(100, Duration::from_millis(800));
    let settings = Settings {
        cran_mirror: fixture.url.clone(),
        use_cache: false,
        ..Default::default()
    };
    let start = Instant::now();
    let cancelled = AtomicBool::new(false);
    let budget = crate::search::RequestBudget::new(200);
    let client = reqwest::Client::builder().no_proxy().build().unwrap();
    let roots = roots();
    let deadline = start + Duration::from_millis(150);
    let round_text = crate::search::RoundTextCache::new();
    let result = crate::search::await_or_stop(
        crate::dependency::resolve_dependencies_inner(
            None,
            &client,
            &roots,
            &settings,
            &cancelled,
            &budget,
            deadline,
            &round_text,
        ),
        &cancelled,
        &budget,
        deadline,
    )
    .await;
    assert_eq!(result.unwrap_err(), "检索任务超时");
    let return_elapsed = start.elapsed();
    assert!(
        return_elapsed < Duration::from_millis(800),
        "不能等待慢响应完成才返回"
    );
    assert_eq!(
        fixture.requests.load(Ordering::SeqCst),
        1,
        "必须实际进入慢请求路径"
    );
    assert_eq!(budget.remaining(), 199);
    tokio::time::sleep(Duration::from_millis(850)).await;
    assert_eq!(fixture.requests.load(Ordering::SeqCst), 1);
    assert_eq!(budget.remaining(), 199);
    assert!(
        round_text
            .dependency_cell(&format!("{}/web/packages/root/DESCRIPTION", fixture.url))
            .unwrap()
            .get()
            .is_none(),
        "超时下载不能初始化共享元数据"
    );
    println!(
        "BENCH slow deadline_ms=150 return_ms={} requests_after_response=1 budget_remaining=199",
        return_elapsed.as_millis()
    );
}

#[test]
#[ignore = "集成性能基准，CI 单独执行"]
fn baseline_large_cache() {
    let start = Instant::now();
    let mut cache = std::collections::HashMap::new();
    for i in 0..10000 {
        let result = SearchResult {
            package: format!("pkg{i}"),
            real_name: format!("pkg{i}"),
            source: "cran".into(),
            latest_version: "1.0".into(),
            found: true,
            ..Default::default()
        };
        cache.insert(
            result.package.clone(),
            crate::search::cache_entry_from_result(&result, None, "1800000000".into()),
        );
    }
    let encoded = serde_json::to_vec(&cache).unwrap();
    let decoded: std::collections::HashMap<String, crate::models::PackageCacheEntry> =
        serde_json::from_slice(&encoded).unwrap();
    assert_eq!(decoded.len(), 10000);
    assert_eq!(
        serde_json::to_value(&decoded).unwrap(),
        serde_json::to_value(&cache).unwrap()
    );
    let index_start = Instant::now();
    let index = crate::search::index_cache(&decoded);
    let index_elapsed = index_start.elapsed();
    assert_eq!(index.len(), 10000);
    assert_eq!(index.values().map(Vec::len).sum::<usize>(), decoded.len());
    let lookup_start = Instant::now();
    for _ in 0..10 {
        for i in 0..10000 {
            let key = format!("pkg{i}");
            let entries = &index[&key];
            assert_eq!(entries.len(), 1);
            assert!(
                std::ptr::eq(entries[0], &decoded[&key]),
                "索引应借用原条目而非复制"
            );
            assert!(!index.contains_key(&format!("missing{i}")));
        }
    }
    let lookup_elapsed = lookup_start.elapsed();
    assert_eq!(index.len(), 10000, "未命中查询不得新增索引条目");
    assert!(start.elapsed() < Duration::from_secs(20));
    println!(
        "BENCH cache entries=10000 hits=100000 misses=100000 bytes={} index_us={} lookup_ms={} elapsed_ms={}",
        encoded.len(),
        index_elapsed.as_micros(),
        lookup_elapsed.as_millis(),
        start.elapsed().as_millis()
    );
}
