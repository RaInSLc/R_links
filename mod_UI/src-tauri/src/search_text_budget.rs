use std::sync::atomic::{AtomicUsize, Ordering};

pub(crate) const MAX_SHARED_TEXT_BYTES: usize = 8 * 1024 * 1024;
pub(crate) const MAX_DEPENDENCY_TEXT_BYTES: usize = 16 * 1024 * 1024;

pub(crate) struct TextBudget {
    used: AtomicUsize,
    reserved: AtomicUsize,
    limit: usize,
}

impl TextBudget {
    pub(crate) fn new(limit: usize) -> Self {
        Self {
            used: AtomicUsize::new(0),
            reserved: AtomicUsize::new(0),
            limit,
        }
    }

    fn reserve(&self, bytes: usize) -> Option<Reservation<'_>> {
        self.used
            .fetch_update(Ordering::SeqCst, Ordering::SeqCst, |used| {
                used.checked_add(bytes).filter(|total| *total <= self.limit)
            })
            .ok()?;
        self.reserved.fetch_add(bytes, Ordering::SeqCst);
        Some(Reservation {
            budget: self,
            bytes,
        })
    }

    pub(crate) fn used(&self) -> usize {
        self.used.load(Ordering::SeqCst)
    }
    pub(crate) fn reserved(&self) -> usize {
        self.reserved.load(Ordering::SeqCst)
    }
}

struct Reservation<'a> {
    budget: &'a TextBudget,
    bytes: usize,
}

impl Reservation<'_> {
    fn retain(mut self, capacity: usize) -> bool {
        if capacity > self.bytes {
            let Some(mut extra) = self.budget.reserve(capacity - self.bytes) else {
                return false;
            };
            self.budget
                .reserved
                .fetch_sub(extra.bytes, Ordering::SeqCst);
            extra.bytes = 0;
        } else {
            self.budget
                .used
                .fetch_sub(self.bytes - capacity, Ordering::SeqCst);
        }
        // 无淘汰：成功值与预算均归轮次所有，直到整个轮次销毁。
        self.budget.reserved.fetch_sub(self.bytes, Ordering::SeqCst);
        self.bytes = 0;
        true
    }
}

impl Drop for Reservation<'_> {
    fn drop(&mut self) {
        self.budget.used.fetch_sub(self.bytes, Ordering::SeqCst);
        self.budget.reserved.fetch_sub(self.bytes, Ordering::SeqCst);
    }
}

pub(crate) enum InitError<T = String> {
    Fetch(String),
    Bypass,
    Uncached(Option<T>),
}

#[cfg(test)]
pub(crate) async fn initialize_text(
    budget: &TextBudget,
    fetch: impl std::future::Future<Output = Result<Option<String>, String>>,
) -> Result<Option<String>, InitError> {
    initialize_text_with_limit(budget, super::MAX_TEXT_RESPONSE_BYTES, fetch).await
}

pub(crate) async fn initialize_text_with_limit(
    budget: &TextBudget,
    response_limit: usize,
    fetch: impl std::future::Future<Output = Result<Option<String>, String>>,
) -> Result<Option<String>, InitError> {
    initialize_value(budget, response_limit, fetch, String::capacity).await
}

pub(crate) async fn initialize_value<T>(
    budget: &TextBudget,
    response_limit: usize,
    fetch: impl std::future::Future<Output = Result<Option<T>, String>>,
    capacity: impl FnOnce(&T) -> usize,
) -> Result<Option<T>, InitError<T>> {
    let mut reservation = budget.reserve(response_limit);
    // 只等待可能归还的在途预留；永久已满直接回退，最多等待40ms。
    for _ in 0..4 {
        if reservation.is_some() || budget.reserved.load(Ordering::SeqCst) == 0 {
            break;
        }
        tokio::time::sleep(std::time::Duration::from_millis(10)).await;
        reservation = budget.reserve(response_limit);
    }
    let reservation = reservation.ok_or(InitError::Bypass)?;
    let value = fetch.await.map_err(InitError::Fetch)?;
    let capacity = value.as_ref().map_or(0, capacity);
    if !reservation.retain(capacity) {
        return Err(InitError::Uncached(value));
    }
    Ok(value)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn text_budget_settles_capacity_and_bypasses_without_fetching() {
        let budget = TextBudget::new(super::super::MAX_TEXT_RESPONSE_BYTES);
        let text = initialize_text(&budget, async { Ok(Some(String::with_capacity(1024))) })
            .await
            .ok()
            .unwrap();
        assert_eq!(budget.used(), text.as_ref().unwrap().capacity());
        let rejected = initialize_text(&budget, async { panic!("超限不得发送共享请求") }).await;
        assert!(matches!(rejected, Err(InitError::Bypass)));
        assert_eq!(budget.used(), 1024);
    }

    #[tokio::test]
    async fn text_budget_error_none_and_async_cancellation_release_reservation() {
        let budget = TextBudget::new(super::super::MAX_TEXT_RESPONSE_BYTES);
        assert!(matches!(
            initialize_text(&budget, async { Err("失败".into()) }).await,
            Err(InitError::Fetch(_))
        ));
        assert_eq!(budget.used(), 0);
        assert!(initialize_text(&budget, async { Ok(None) })
            .await
            .ok()
            .unwrap()
            .is_none());
        assert_eq!(budget.used(), 0);
        let result = tokio::time::timeout(
            std::time::Duration::from_millis(10),
            initialize_text(&budget, std::future::pending()),
        )
        .await;
        assert!(result.is_err());
        assert_eq!(budget.used(), 0);
        assert!(initialize_text(&budget, async { Ok(Some("重试".into())) })
            .await
            .is_ok());
    }

    #[tokio::test]
    async fn text_budget_oversized_capacity_is_returned_without_retention() {
        let budget = TextBudget::new(super::super::MAX_TEXT_RESPONSE_BYTES);
        let text = String::with_capacity(super::super::MAX_TEXT_RESPONSE_BYTES + 1);
        assert!(matches!(
            initialize_text(&budget, async { Ok(Some(text)) }).await,
            Err(InitError::Uncached(Some(_)))
        ));
        assert_eq!(budget.used(), 0);
    }

    #[tokio::test]
    async fn temporary_reservation_waits_for_release_and_cancelled_wait_leaks_nothing() {
        let budget = TextBudget::new(16);
        let held = budget.reserve(16).unwrap();
        let release = async {
            tokio::time::sleep(std::time::Duration::from_millis(5)).await;
            drop(held);
        };
        let initialize = initialize_text_with_limit(&budget, 16, async { Ok(Some("ok".into())) });
        let (_, result) = tokio::join!(release, initialize);
        assert!(result.is_ok());
        assert_eq!(budget.used(), 2);
        assert_eq!(budget.reserved.load(Ordering::SeqCst), 0);

        let held = budget.reserve(14).unwrap();
        let cancelled = tokio::time::timeout(
            std::time::Duration::from_millis(2),
            initialize_text_with_limit(&budget, 16, async { panic!("等待取消不得请求") }),
        )
        .await;
        assert!(cancelled.is_err());
        assert_eq!(budget.used(), 16);
        drop(held);
        assert_eq!(budget.used(), 2);
        assert_eq!(budget.reserved.load(Ordering::SeqCst), 0);
    }
}
