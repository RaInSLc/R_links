use crate::models::{SearchResult, Settings, MAX_PACKAGE_LINES};
use crate::search_sanitize::sanitize_log_message;
use regex::Regex;
use reqwest::Client;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::HashMap;
use std::future::Future;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::OnceLock;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use tauri::{AppHandle, Emitter};
use tokio::sync::{OwnedSemaphorePermit, Semaphore};
pub(crate) const BIOC_VERSIONS: &[&str] = &[
    "3.23", "3.22", "3.21", "3.20", "3.19", "3.18", "3.17", "3.16", "3.15", "3.14", "3.13", "3.12",
    "3.11", "3.10", "3.9", "3.8", "3.7", "3.6", "3.5", "3.4", "3.3", "3.2", "3.1", "3.0",
];
pub(crate) const BIOC_CATEGORIES: &[&str] =
    &["bioc", "data/annotation", "data/experiment", "workflows"];
pub(crate) const MAX_TEXT_RESPONSE_BYTES: usize = 512 * 1024;
/// 限长常量统一收敛到 `crate::limits`，此处仅保留 re-export 以维持
/// `crate::search::MAX_DESCRIPTION_BYTES` 既有引用路径不变。
pub(crate) use crate::limits::MAX_DESCRIPTION_BYTES;
pub(crate) const MAX_DESCRIPTION_LINES: usize = 1_000;
pub(crate) const MAX_DESCRIPTION_LINE_CHARS: usize = 2_048;
pub(crate) const MAX_JSON_RESPONSE_BYTES: usize = 1024 * 1024;
pub(crate) const MAX_GITHUB_SEARCH_ITEMS: usize = 10;
pub(crate) const MAX_GITHUB_REPOSITORY_CHARS: usize = 200;
pub(crate) const MAX_SEARCH_HTTP_REQUESTS: usize = 200;
pub(crate) const MAX_HOST_IN_FLIGHT_REQUESTS: usize = 4;
pub(crate) const MAX_SEARCH_DURATION: Duration = Duration::from_secs(300);
pub(crate) const MAX_SEARCH_RESULTS: usize = MAX_PACKAGE_LINES * 16;
pub(crate) const MAX_SEARCH_LOGS: usize = 1_000;
pub(crate) const SEARCH_STOP_POLL_INTERVAL: Duration = Duration::from_millis(100);
pub(crate) const SEARCH_STOPPED_ERROR: &str = "检索已停止";
pub(crate) const SEARCH_LOGS_TRUNCATED_MESSAGE: &str = "检索日志达到上限，后续日志已停止记录";
pub(crate) const SEARCH_RESULTS_TRUNCATED_MESSAGE: &str = "检索结果达到上限，后续来源请求已停止";
pub(crate) const AUTO_RETRY_LIMIT: usize = 1;
pub(crate) const R_FORGE_PACKAGES_URL: &str = "https://r-forge.r-project.org/src/contrib/PACKAGES";
pub(crate) const R_FORGE_REPOS_URL: &str = "https://R-Forge.R-project.org";
pub(crate) static HTML_VERSION_RE: OnceLock<Regex> = OnceLock::new();

#[derive(Debug, Deserialize)]
pub(crate) struct GithubSearchResponse {
    pub(crate) items: Vec<GithubRepository>,
}

#[derive(Debug, Deserialize)]
pub(crate) struct GithubRepository {
    pub(crate) full_name: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct GithubDescription {
    pub(crate) package_name: String,
    pub(crate) version: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct SearchLogBatchEvent {
    pub run_id: u64,
    pub messages: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct SearchProgressEvent {
    pub run_id: u64,
    pub result: SearchResult,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct SearchProgressBatchEvent {
    run_id: u64,
    results: Vec<SearchResult>,
}

pub(crate) fn emit_result_batch(app: &AppHandle, run_id: u64, results: &[SearchResult]) {
    for batch in results.chunks(32) {
        let _ = app.emit(
            "search-progress",
            SearchProgressBatchEvent {
                run_id,
                results: batch.to_vec(),
            },
        );
    }
}

pub(crate) fn emit_log_batch(app: &AppHandle, run_id: u64, messages: &[String]) {
    for batch in messages.chunks(32) {
        let _ = app.emit(
            "search-log-batch",
            SearchLogBatchEvent {
                run_id,
                messages: batch.to_vec(),
            },
        );
    }
}

pub(crate) struct RequestBudget {
    remaining: AtomicUsize,
    exhausted: AtomicBool,
    host_limits: Mutex<HashMap<String, Arc<Semaphore>>>,
}

impl RequestBudget {
    pub(crate) fn new(limit: usize) -> Self {
        Self {
            remaining: AtomicUsize::new(limit),
            exhausted: AtomicBool::new(false),
            host_limits: Mutex::new(HashMap::new()),
        }
    }

    pub(crate) fn try_acquire(&self) -> Result<(), String> {
        let result = self
            .remaining
            .fetch_update(Ordering::SeqCst, Ordering::SeqCst, |remaining| {
                if remaining > 0 {
                    Some(remaining - 1)
                } else {
                    None
                }
            })
            .map(|_| ())
            .map_err(|_| {
                format!("单次检索 HTTP 请求数超过上限 {MAX_SEARCH_HTTP_REQUESTS}，任务已停止")
            });
        if result.is_err() {
            self.exhausted.store(true, Ordering::SeqCst);
        }
        result
    }

    pub(crate) fn is_exhausted(&self) -> bool {
        self.exhausted.load(Ordering::SeqCst)
    }

    /// 当前剩余可用请求数。用于阶段级预算决策
    /// （如 GitHub DESCRIPTION 探测在余量不足时降级）。
    pub(crate) fn remaining(&self) -> usize {
        self.remaining.load(Ordering::SeqCst)
    }

    pub(crate) async fn acquire_host(
        &self,
        host: &str,
        cancelled: &AtomicBool,
        deadline: Instant,
    ) -> Result<OwnedSemaphorePermit, String> {
        let semaphore = {
            let mut limits = self
                .host_limits
                .lock()
                .map_err(|_| "主机请求限制器状态不可用".to_string())?;
            limits
                .entry(host.to_ascii_lowercase())
                .or_insert_with(|| Arc::new(Semaphore::new(MAX_HOST_IN_FLIGHT_REQUESTS)))
                .clone()
        };
        tokio::select! {
            biased;
            _ = wait_until_search_stopped(cancelled, self) => Err(SEARCH_STOPPED_ERROR.to_string()),
            _ = tokio::time::sleep_until(tokio::time::Instant::from_std(deadline)) => {
                Err("检索任务超时".to_string())
            }
            permit = semaphore.acquire_owned() => permit
                .map_err(|_| "主机请求限制器已关闭".to_string()),
        }
    }
}

/// 单个检索轮次内共享的只读文本缓存。
/// 仅用于与包名、版本和鉴权无关的静态索引（当前为 R-Forge `PACKAGES`），
/// 避免同一轮次内多个包重复下载同一份大索引。
pub(crate) struct RoundTextCache {
    pub(crate) text_budget: super::search_text_budget::TextBudget,
    pub(crate) dependency_budget: super::search_text_budget::TextBudget,
    pub(crate) json_budget: super::search_text_budget::TextBudget,
    pub(crate) cache_hits: AtomicUsize,
    pub(crate) cache_waits: AtomicUsize,
    pub(crate) cache_bypasses: AtomicUsize,
    pub(crate) entry_bypasses: AtomicUsize,
    pub(crate) r_forge_index: Arc<tokio::sync::OnceCell<String>>,
    shared: Mutex<HashMap<String, Arc<tokio::sync::OnceCell<Option<String>>>>>,
    dependency: DependencyTextCache,
    json: Mutex<HashMap<String, Arc<tokio::sync::OnceCell<Option<Value>>>>>,
}

/// 通用文本请求的轮次级条目上限。
/// 另有 8 MiB 的普通文本保留容量预算；条目限制也约束空结果和失败单元。
/// 请求及返回值副本的瞬态占用不属于该保留预算。
pub(crate) const MAX_SHARED_TEXT_ENTRIES: usize = 32;
/// 依赖元数据的轮次级条目上限。Bioc 依赖会按分类重复请求同一批
/// `PACKAGES` 索引，单条上限为 `MAX_DEPENDENCY_METADATA_BYTES`；
/// 8 条覆盖 release 与指定版本的主要分类组合。
pub(crate) const MAX_DEPENDENCY_TEXT_ENTRIES: usize = 8;

type DependencyTextCache = Mutex<HashMap<String, Arc<tokio::sync::OnceCell<Option<Arc<String>>>>>>;

impl RoundTextCache {
    pub(crate) fn new() -> Self {
        Self {
            text_budget: super::search_text_budget::TextBudget::new(
                super::search_text_budget::MAX_SHARED_TEXT_BYTES,
            ),
            dependency_budget: super::search_text_budget::TextBudget::new(
                super::search_text_budget::MAX_DEPENDENCY_TEXT_BYTES,
            ),
            json_budget: super::search_text_budget::TextBudget::new(
                super::search_json_budget::JSON_CACHE_BYTES,
            ),
            cache_hits: AtomicUsize::new(0),
            cache_waits: AtomicUsize::new(0),
            cache_bypasses: AtomicUsize::new(0),
            entry_bypasses: AtomicUsize::new(0),
            r_forge_index: Arc::new(tokio::sync::OnceCell::new()),
            shared: Mutex::new(HashMap::new()),
            dependency: Mutex::new(HashMap::new()),
            json: Mutex::new(HashMap::new()),
        }
    }

    /// 返回 URL 对应的共享单元；达到条目上限后返回 `None`，调用方改为普通请求。
    /// 仅 `get_text` 使用：该入口从不附加 GitHub Token，因此不存在鉴权串用。
    #[cfg(test)]
    pub(crate) fn shared_cell(
        &self,
        url: &str,
    ) -> Option<Arc<tokio::sync::OnceCell<Option<String>>>> {
        self.text_cell(url, MAX_TEXT_RESPONSE_BYTES)
    }

    pub(crate) fn text_cell(
        &self,
        url: &str,
        response_limit: usize,
    ) -> Option<Arc<tokio::sync::OnceCell<Option<String>>>> {
        let cell = shared_cell_from(
            &self.shared,
            &format!("{response_limit}:{url}"),
            MAX_SHARED_TEXT_ENTRIES,
        );
        if cell.is_none() {
            self.entry_bypasses.fetch_add(1, Ordering::SeqCst);
        }
        cell
    }

    /// 返回依赖元数据 URL 对应的共享单元；达到条目上限后返回 `None`。
    /// 依赖路径同样不附加 Token，且只访问公共元数据地址。
    pub(crate) fn dependency_cell(
        &self,
        url: &str,
    ) -> Option<Arc<tokio::sync::OnceCell<Option<Arc<String>>>>> {
        let cell = shared_cell_from(&self.dependency, url, MAX_DEPENDENCY_TEXT_ENTRIES);
        if cell.is_none() {
            self.entry_bypasses.fetch_add(1, Ordering::SeqCst);
        }
        cell
    }

    /// 返回无鉴权 JSON 请求的轮次级共享单元；GitHub API 请求不使用此缓存。
    pub(crate) fn json_cell(&self, url: &str) -> Option<Arc<tokio::sync::OnceCell<Option<Value>>>> {
        let cell = shared_cell_from(&self.json, url, MAX_SHARED_TEXT_ENTRIES);
        if cell.is_none() {
            self.entry_bypasses.fetch_add(1, Ordering::SeqCst);
        }
        cell
    }
}

fn shared_cell_from<T>(
    entries: &Mutex<HashMap<String, Arc<tokio::sync::OnceCell<Option<T>>>>>,
    url: &str,
    limit: usize,
) -> Option<Arc<tokio::sync::OnceCell<Option<T>>>> {
    let mut entries = entries.lock().unwrap_or_else(|error| error.into_inner());
    if let Some(cell) = entries.get(url) {
        return Some(cell.clone());
    }
    if entries.len() >= limit {
        // 仅回收无外部持有者的空单元，不能拆散在途初始化或等待者。
        entries.retain(|_, cell| cell.get().is_some() || Arc::strong_count(cell) > 1);
        if entries.len() >= limit {
            return None;
        }
    }
    let cell = Arc::new(tokio::sync::OnceCell::new());
    entries.insert(url.to_string(), cell.clone());
    Some(cell)
}

pub(crate) struct SearchContext<'a> {
    pub(crate) failure_kind: std::sync::Mutex<Option<crate::search::FailureKind>>,
    pub(crate) log_emitter: Option<(&'a AppHandle, u64)>,
    pub(crate) client: &'a Client,
    pub(crate) settings: &'a Settings,
    pub(crate) round_text: &'a RoundTextCache,
    pub(crate) cancelled: &'a AtomicBool,
    pub(crate) budget: &'a RequestBudget,
    pub(crate) deadline: Instant,
    pub(crate) timed_out: &'a AtomicBool,
    pub(crate) logs: &'a mut Vec<String>,
    pub(crate) result_limit_reached: bool,
    pub(crate) github_rate_limited: bool,
}

impl SearchContext<'_> {
    pub(crate) fn is_stopped(&self) -> bool {
        self.result_limit_reached || search_stopped(self.cancelled, self.budget)
    }

    pub(crate) fn is_expired(&self) -> bool {
        if self.timed_out.load(Ordering::SeqCst) {
            return true;
        }
        if Instant::now() >= self.deadline {
            self.timed_out.store(true, Ordering::SeqCst);
            return true;
        }
        false
    }

    pub(crate) fn should_stop(&self) -> bool {
        self.is_stopped() || self.is_expired()
    }

    pub(crate) fn log(&mut self, message: &str) {
        if let Some((app, run_id)) = self.log_emitter {
            log(app, run_id, self.logs, message);
        } else {
            let _ = append_search_log(self.logs, message);
        }
    }

    pub(crate) fn acquire_request_budget(&mut self) -> bool {
        match self.budget.try_acquire() {
            Ok(()) => true,
            Err(message) => {
                let message = sanitize_log_message(&message);
                if !self.logs.iter().any(|log| log == &message) {
                    self.log(&message);
                }
                false
            }
        }
    }
}

pub(crate) fn search_stopped(cancelled: &AtomicBool, budget: &RequestBudget) -> bool {
    cancelled.load(Ordering::SeqCst) || budget.is_exhausted()
}

pub(crate) async fn wait_until_search_stopped(cancelled: &AtomicBool, budget: &RequestBudget) {
    while !search_stopped(cancelled, budget) {
        tokio::time::sleep(SEARCH_STOP_POLL_INTERVAL).await;
    }
}

pub(crate) async fn await_or_stop<T>(
    future: impl Future<Output = T>,
    cancelled: &AtomicBool,
    budget: &RequestBudget,
    deadline: Instant,
) -> Result<T, String> {
    if search_stopped(cancelled, budget) {
        return Err(SEARCH_STOPPED_ERROR.to_string());
    }

    tokio::select! {
        biased;
        _ = wait_until_search_stopped(cancelled, budget) => Err(SEARCH_STOPPED_ERROR.to_string()),
        _ = tokio::time::sleep_until(tokio::time::Instant::from_std(deadline)) => Err("检索任务超时".to_string()),
        result = future => Ok(result),
    }
}

pub(crate) fn append_search_log(logs: &mut Vec<String>, message: &str) -> Option<String> {
    if logs.len() >= MAX_SEARCH_LOGS {
        return None;
    }
    let message = if logs.len() + 1 == MAX_SEARCH_LOGS {
        SEARCH_LOGS_TRUNCATED_MESSAGE.to_string()
    } else {
        sanitize_log_message(message)
    };
    logs.push(message.clone());
    Some(message)
}

pub(crate) fn log(app: &AppHandle, run_id: u64, logs: &mut Vec<String>, message: &str) {
    if let Some(message) = append_search_log(logs, message) {
        let _ = app.emit(
            "search-log-batch",
            SearchLogBatchEvent {
                run_id,
                messages: vec![message],
            },
        );
    }
}

#[cfg(test)]
#[path = "search_context_tests.rs"]
mod tests;
