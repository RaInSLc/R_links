use super::*;

impl RoundTextCache {
    pub(crate) fn observe_cell<T>(&self, cell: &std::sync::Arc<tokio::sync::OnceCell<T>>) {
        if cell.get().is_some() {
            self.cache_hits.fetch_add(1, Ordering::SeqCst);
        }
    }

    pub(crate) fn diagnostic_summary(&self, requests: usize) -> String {
        format!(
            "轮次诊断：已获准请求={}，缓存命中={}，合并完成={}，字节回退={}，条目拒绝={}，计费字节={}/{}/{}，在途预留={}/{}/{}（文本/依赖/JSON）",
            requests,
            self.cache_hits.load(Ordering::SeqCst),
            self.cache_waits.load(Ordering::SeqCst),
            self.cache_bypasses.load(Ordering::SeqCst),
            self.entry_bypasses.load(Ordering::SeqCst),
            self.text_budget.used(),
            self.dependency_budget.used(),
            self.json_budget.used(),
            self.text_budget.reserved(),
            self.dependency_budget.reserved(),
            self.json_budget.reserved()
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn diagnostics_count_hits_and_entry_rejections_without_urls() {
        let cache = RoundTextCache::new();
        let cell = cache
            .shared_cell("https://example.invalid/private?token=hidden")
            .unwrap();
        cell.set(Some("ok".into())).unwrap();
        cache.observe_cell(&cell);
        let held: Vec<_> = (1..MAX_SHARED_TEXT_ENTRIES)
            .map(|i| cache.shared_cell(&i.to_string()).unwrap())
            .collect();
        assert!(cache.shared_cell("overflow").is_none());
        let summary = cache.diagnostic_summary(2);
        assert!(summary.contains("已获准请求=2"));
        assert!(summary.contains("缓存命中=1"));
        assert!(summary.contains("条目拒绝=1"));
        assert!(!summary.contains("hidden"));
        drop(held);
        assert!(cache.shared_cell("recovered").is_some());
    }
}
