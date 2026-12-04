use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Instant;

use reqwest::{Client, StatusCode};
use serde::de::DeserializeOwned;
use url::Url;

use super::{conda_version, CondaResponse, PypiResponse, RequestBudget, SearchResult};
use crate::models::normalize_pip_index;
use crate::search::{await_or_stop, FailureKind};

const MAX_MULTI_METADATA_BYTES: usize = 8 * 1024 * 1024;

#[allow(clippy::too_many_arguments)]
pub(super) async fn search_one_multi(
    client: &Client,
    cancelled: &AtomicBool,
    budget: &RequestBudget,
    deadline: Instant,
    ecosystem: &str,
    name: &str,
    requested: &str,
    pip_index: &str,
    conda_channels: &[String],
    index: usize,
    total: usize,
    logs: &mut Vec<String>,
) -> SearchResult {
    logs.push(format!(
        "[{}/{}] 检索 {}{}",
        index + 1,
        total,
        name,
        if requested.is_empty() {
            String::new()
        } else {
            format!(" {requested}")
        }
    ));

    if cancelled.load(Ordering::SeqCst) || budget.is_exhausted() {
        let mut result = not_found_result(name, requested, ecosystem, "检索已停止");
        result.status = "cancelled".into();
        return result;
    }

    let mut found = false;
    let mut version = String::new();
    let mut repository = String::new();
    let mut failure = None;

    if ecosystem == "pip" {
        let base = match normalize_pip_index(pip_index) {
            Ok(base) => base,
            Err(error) => {
                logs.push(format!("Pip Index URL 无效: {error}"));
                let mut result = not_found_result(name, requested, ecosystem, "Pip Index URL 无效");
                result.status = "error".into();
                return result;
            }
        };
        if base.is_empty() {
            logs.push("Pip Index URL 无效".to_string());
            let mut result = not_found_result(name, requested, ecosystem, "Pip Index URL 无效");
            result.status = "error".into();
            return result;
        }
        let url = format!("{base}/pypi/{}/json", urlencoding::encode(name));
        match request_metadata::<PypiResponse>(client, &url, cancelled, budget, deadline).await {
            Ok(Some(payload)) => {
                version = if requested.is_empty() {
                    payload.info.version.unwrap_or_default()
                } else {
                    let metadata = CondaResponse {
                        latest_version: None,
                        versions: Some(
                            payload
                                .releases
                                .iter()
                                .filter(|(_, files)| {
                                    files.as_array().is_some_and(|files| !files.is_empty())
                                })
                                .map(|(version, _)| version.clone())
                                .collect(),
                        ),
                    };
                    conda_version(&metadata, requested).unwrap_or_default()
                };
                found = !version.is_empty();
            }
            Ok(None) => {}
            Err(kind) => {
                failure = Some(kind);
                logs.push(format!("Pip {} 请求失败（{:?}）", name, kind));
            }
        }
        repository = base;
    } else {
        for channel in conda_channels
            .iter()
            .map(|c| c.trim())
            .filter(|c| !c.is_empty())
        {
            if cancelled.load(Ordering::SeqCst) || budget.is_exhausted() {
                break;
            }
            let url = format!(
                "https://api.anaconda.org/package/{}/{}",
                urlencoding::encode(channel),
                urlencoding::encode(name)
            );
            match request_metadata::<CondaResponse>(client, &url, cancelled, budget, deadline).await
            {
                Ok(Some(payload)) => {
                    if let Some(matched) = conda_version(&payload, requested) {
                        version = matched;
                        found = true;
                        repository = channel.to_string();
                        break;
                    }
                }
                Ok(None) => {}
                Err(kind) => {
                    failure = Some(kind);
                    logs.push(format!("Conda {}/{} 请求失败（{:?}）", channel, name, kind));
                }
            }
        }
    }

    let status = if found {
        "found"
    } else if cancelled.load(Ordering::SeqCst) || budget.is_exhausted() {
        "cancelled"
    } else {
        failure.map_or("notFound", |kind| kind.status())
    };
    SearchResult {
        package: name.to_string(),
        requested_version: requested.to_string(),
        latest_version: version,
        repository,
        real_name: name.to_string(),
        source: ecosystem.to_string(),
        found,
        message: if found {
            "检索成功"
        } else if status != "notFound" {
            "部分来源请求失败，请按失败类别重试"
        } else {
            "所有配置来源均未找到"
        }
        .to_string(),
        status: status.to_string(),
        stage: "final".to_string(),
    }
}

pub(super) fn not_found_result(
    name: &str,
    requested: &str,
    ecosystem: &str,
    message: &str,
) -> SearchResult {
    SearchResult {
        package: name.to_string(),
        requested_version: requested.to_string(),
        latest_version: String::new(),
        repository: String::new(),
        real_name: name.to_string(),
        source: ecosystem.to_string(),
        found: false,
        message: message.to_string(),
        status: "notFound".to_string(),
        stage: "final".to_string(),
    }
}

async fn request_metadata<T: DeserializeOwned>(
    client: &Client,
    url: &str,
    cancelled: &AtomicBool,
    budget: &RequestBudget,
    deadline: Instant,
) -> Result<Option<T>, FailureKind> {
    let parsed = Url::parse(url).map_err(|_| FailureKind::Network)?;
    let host = parsed.host_str().ok_or(FailureKind::Network)?;
    if budget.try_acquire().is_err() {
        return Err(FailureKind::Network);
    }
    let _permit = budget
        .acquire_host(host, cancelled, deadline)
        .await
        .map_err(|_| FailureKind::Timeout)?;
    let response = await_or_stop(client.get(url).send(), cancelled, budget, deadline)
        .await
        .map_err(|_| FailureKind::Timeout)?
        .map_err(|error| network_failure(&error))?;
    if response.status() == StatusCode::NOT_FOUND {
        return Ok(None);
    }
    if !response.status().is_success() {
        return Err(http_failure(response.status()));
    }
    read_metadata(response, cancelled, budget, deadline)
        .await
        .map(Some)
}

async fn read_metadata<T: DeserializeOwned>(
    mut response: reqwest::Response,
    cancelled: &AtomicBool,
    budget: &RequestBudget,
    deadline: Instant,
) -> Result<T, crate::search::FailureKind> {
    if response
        .content_length()
        .is_some_and(|length| length > MAX_MULTI_METADATA_BYTES as u64)
    {
        return Err(crate::search::FailureKind::SizeLimit);
    }
    let mut body = Vec::new();
    while let Some(chunk) = await_or_stop(response.chunk(), cancelled, budget, deadline)
        .await
        .map_err(|_| FailureKind::Timeout)?
        .map_err(|error| network_failure(&error))?
    {
        if body.len().saturating_add(chunk.len()) > MAX_MULTI_METADATA_BYTES {
            return Err(crate::search::FailureKind::SizeLimit);
        }
        body.extend_from_slice(&chunk);
    }
    serde_json::from_slice(&body).map_err(|_| crate::search::FailureKind::Parse)
}

#[cfg(test)]
async fn read_metadata_for_test<T: DeserializeOwned>(
    response: reqwest::Response,
) -> Result<T, crate::search::FailureKind> {
    let cancelled = AtomicBool::new(false);
    let budget = RequestBudget::new(10);
    read_metadata(
        response,
        &cancelled,
        &budget,
        Instant::now() + std::time::Duration::from_secs(5),
    )
    .await
}

fn http_failure(status: StatusCode) -> crate::search::FailureKind {
    if status == StatusCode::TOO_MANY_REQUESTS {
        crate::search::FailureKind::RateLimited
    } else {
        crate::search::FailureKind::Network
    }
}

fn network_failure(error: &reqwest::Error) -> crate::search::FailureKind {
    if error.is_timeout() {
        crate::search::FailureKind::Timeout
    } else {
        crate::search::FailureKind::Network
    }
}

#[cfg(test)]
mod failure_tests {
    use super::*;
    use crate::search::FailureKind;
    use std::io::{Read, Write};

    async fn response(headers: &str, body: &str) -> reqwest::Response {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let address = listener.local_addr().unwrap();
        let wire = format!("HTTP/1.1 200 OK\r\n{headers}\r\nConnection: close\r\n\r\n{body}");
        let server = std::thread::spawn(move || {
            let (mut socket, _) = listener.accept().unwrap();
            let mut input = [0; 4096];
            let _bytes_read = socket.read(&mut input).unwrap();
            socket.write_all(wire.as_bytes()).unwrap();
        });
        let response = Client::builder()
            .no_proxy()
            .build()
            .unwrap()
            .get(format!("http://{address}"))
            .send()
            .await
            .unwrap();
        server.join().unwrap();
        response
    }

    #[tokio::test]
    async fn metadata_failure_contract_is_typed_and_recoverable() {
        let invalid = response("Content-Length: 1", "{").await;
        assert!(matches!(
            read_metadata_for_test::<serde_json::Value>(invalid).await,
            Err(FailureKind::Parse)
        ));
        let oversized = response("Content-Length: 8388609", "").await;
        assert!(matches!(
            read_metadata_for_test::<serde_json::Value>(oversized).await,
            Err(FailureKind::SizeLimit)
        ));
        let valid = response("Content-Length: 2", "{}").await;
        assert!(read_metadata_for_test::<serde_json::Value>(valid)
            .await
            .is_ok());
        assert_eq!(
            http_failure(StatusCode::TOO_MANY_REQUESTS).status(),
            "rateLimited"
        );
        assert_eq!(
            http_failure(StatusCode::INTERNAL_SERVER_ERROR).status(),
            "error"
        );
        println!("EVIDENCE multi malformed=parseError oversized=sizeLimit recovered=true http429=rateLimited http500=error");
    }
}
