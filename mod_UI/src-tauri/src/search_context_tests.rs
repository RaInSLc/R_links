use super::*;

#[tokio::test]
async fn saturated_host_waits_releases_and_does_not_block_other_hosts() {
    let budget = RequestBudget::new(10);
    let cancelled = AtomicBool::new(false);
    let deadline = Instant::now() + Duration::from_secs(2);
    let mut permits = Vec::new();
    for _ in 0..MAX_HOST_IN_FLIGHT_REQUESTS {
        permits.push(
            budget
                .acquire_host("api.github.com", &cancelled, deadline)
                .await
                .unwrap(),
        );
    }
    let waiting = budget.acquire_host("API.GITHUB.COM", &cancelled, deadline);
    tokio::pin!(waiting);
    assert!(
        tokio::time::timeout(Duration::from_millis(20), &mut waiting)
            .await
            .is_err()
    );
    let other = budget
        .acquire_host("cloud.r-project.org", &cancelled, deadline)
        .await
        .unwrap();
    drop(permits.pop());
    let released = tokio::time::timeout(Duration::from_millis(100), &mut waiting)
        .await
        .unwrap()
        .unwrap();
    drop((other, released));
    assert_eq!(budget.remaining(), 10);
}

#[tokio::test]
async fn queued_host_requests_observe_cancellation_and_deadline() {
    let budget = RequestBudget::new(10);
    let cancelled = AtomicBool::new(false);
    let deadline = Instant::now() + Duration::from_secs(2);
    let mut permits = Vec::new();
    for _ in 0..MAX_HOST_IN_FLIGHT_REQUESTS {
        permits.push(
            budget
                .acquire_host("api.github.com", &cancelled, deadline)
                .await
                .unwrap(),
        );
    }
    let expired = budget
        .acquire_host("api.github.com", &cancelled, Instant::now())
        .await;
    assert_eq!(expired.unwrap_err(), "检索任务超时");
    let waiting = budget.acquire_host("api.github.com", &cancelled, deadline);
    let cancel = async {
        tokio::time::sleep(Duration::from_millis(10)).await;
        cancelled.store(true, Ordering::SeqCst);
    };
    let (stopped, ()) = tokio::join!(waiting, cancel);
    assert_eq!(stopped.unwrap_err(), SEARCH_STOPPED_ERROR);
    cancelled.store(false, Ordering::SeqCst);
    drop(permits);
    assert!(budget
        .acquire_host("api.github.com", &cancelled, deadline)
        .await
        .is_ok());
}

#[tokio::test]
async fn host_limiters_are_shared_case_insensitively() {
    let budget = RequestBudget::new(10);
    let cancelled = AtomicBool::new(false);
    let deadline = Instant::now() + Duration::from_secs(1);
    let first = budget
        .acquire_host("API.GITHUB.COM", &cancelled, deadline)
        .await
        .unwrap();
    let second = budget
        .acquire_host("api.github.com", &cancelled, deadline)
        .await
        .unwrap();
    assert_eq!(budget.host_limits.lock().unwrap().len(), 1);
    drop((first, second));
}

#[tokio::test]
async fn host_limiters_keep_different_hosts_independent() {
    let budget = RequestBudget::new(10);
    let cancelled = AtomicBool::new(false);
    let deadline = Instant::now() + Duration::from_secs(1);
    let github = budget
        .acquire_host("api.github.com", &cancelled, deadline)
        .await
        .unwrap();
    let cran = budget
        .acquire_host("cloud.r-project.org", &cancelled, deadline)
        .await
        .unwrap();
    assert_eq!(budget.host_limits.lock().unwrap().len(), 2);
    drop((github, cran));
}
