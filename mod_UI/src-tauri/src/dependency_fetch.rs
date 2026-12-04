use super::dependency_parse::parse_description;
use crate::limits::MAX_DEPENDENCY_METADATA_BYTES;
use crate::logic::{is_valid_package_name, normalize_github_repository};
use crate::search::{await_or_stop, RequestBudget, RoundTextCache};
use crate::search_urls::validate_search_request_url_with_mirror;
use std::sync::atomic::AtomicBool;
use std::time::Instant;

const BIOC_DEPENDENCY_CATEGORIES: &[&str] =
    &["bioc", "data/annotation", "data/experiment", "workflows"];

/// 构造依赖元数据候选 URL。与检索路径使用同一套 URL 校验，避免字符串拼接绕过防御。
pub(crate) fn build_dependency_urls(
    package: &str,
    source: &str,
    repository: &str,
    mirror: &str,
) -> Vec<(String, bool)> {
    let mut urls: Vec<(String, bool)> = Vec::new();
    let mirror_clean = mirror.trim_end_matches('/');

    if source.eq_ignore_ascii_case("cran") || source.eq_ignore_ascii_case("none") {
        urls.push((
            format!("{}/web/packages/{}/DESCRIPTION", mirror_clean, package),
            false,
        ));
    } else if source.eq_ignore_ascii_case("bioc") || source.eq_ignore_ascii_case("biocGit") {
        let bioc_versions =
            if source.eq_ignore_ascii_case("biocGit") && !repository.trim().is_empty() {
                vec![
                    repository.trim().trim_matches('/').to_string(),
                    "release".to_string(),
                ]
            } else {
                vec!["release".to_string()]
            };
        for bioc_version in bioc_versions {
            for category in BIOC_DEPENDENCY_CATEGORIES {
                urls.push((
                    format!("https://bioconductor.org/packages/{bioc_version}/{category}/src/contrib/PACKAGES"),
                    true,
                ));
            }
        }
    } else if source.eq_ignore_ascii_case("github") {
        let candidate = if !repository.trim().is_empty() {
            repository.trim()
        } else if package.contains('/') {
            package
        } else {
            ""
        };
        if let Some(github_repo) = normalize_github_repository(candidate) {
            urls.push((
                format!("https://raw.githubusercontent.com/{github_repo}/master/DESCRIPTION"),
                false,
            ));
            urls.push((
                format!("https://raw.githubusercontent.com/{github_repo}/main/DESCRIPTION"),
                false,
            ));
        }
        if is_valid_package_name(package) {
            urls.push((
                format!("https://raw.githubusercontent.com/cran/{package}/master/DESCRIPTION"),
                false,
            ));
        }
    } else {
        urls.push((
            format!("{}/web/packages/{}/DESCRIPTION", mirror_clean, package),
            false,
        ));
    }

    urls.retain(|(url, _)| {
        #[cfg(test)]
        if test_fixture_url(url, mirror) {
            return true;
        }
        validate_search_request_url_with_mirror(url, Some(mirror)).is_ok()
    });
    urls
}

// 仅测试构建允许同源回环 fixture，生产二进制不包含此通道。
#[cfg(test)]
fn test_fixture_url(value: &str, mirror: &str) -> bool {
    let (Ok(url), Ok(base)) = (url::Url::parse(value), url::Url::parse(mirror)) else {
        return false;
    };
    base.scheme() == "http"
        && base.host_str() == Some("127.0.0.1")
        && base.port().is_some()
        && url.origin() == base.origin()
        && url.username().is_empty()
        && url.password().is_none()
        && url.query().is_none()
        && url.fragment().is_none()
        && url.path().starts_with("/web/packages/")
        && url.path().ends_with("/DESCRIPTION")
}

#[cfg(test)]
#[test]
fn fixture通道仅允许同源回环地址且生产校验仍拒绝() {
    let mirror = "http://127.0.0.1:34567";
    let value = "http://127.0.0.1:34567/web/packages/test/DESCRIPTION";
    assert!(test_fixture_url(value, mirror));
    assert!(validate_search_request_url_with_mirror(value, Some(mirror)).is_err());
    assert!(!test_fixture_url(value, "http://127.0.0.1:34568"));
    assert!(!test_fixture_url(
        "http://example.org:34567/web/packages/test/DESCRIPTION",
        mirror
    ));
}

/// 发送请求获取包的 DESCRIPTION 文本
#[allow(clippy::too_many_arguments)]
pub(crate) async fn fetch_description(
    client: &reqwest::Client,
    package: &str,
    source: &str,
    version: &str,
    repository: &str,
    mirror: &str,
    cancelled: &std::sync::atomic::AtomicBool,
    budget: &crate::search::RequestBudget,
    deadline: std::time::Instant,
    round_text: &RoundTextCache,
) -> Result<String, String> {
    let urls = build_dependency_urls(package, source, repository, mirror);

    for (url, is_packages_index) in urls {
        // 同一轮次内多个依赖包会请求相同的 Bioc `PACKAGES` 索引；
        // 通过轮次缓存共享一次实际下载，失败不入缓存。
        let text = match round_text.dependency_cell(&url) {
            Some(cell) => cell
                .get_or_try_init(|| {
                    fetch_dependency_text(client, &url, cancelled, budget, deadline)
                })
                .await
                .map(|value| value.clone())?,
            None => fetch_dependency_text(client, &url, cancelled, budget, deadline).await?,
        };
        let Some(text) = text else {
            continue;
        };
        if is_packages_index {
            if let Some(entry) = extract_packages_index_entry(&text, package, version) {
                return Ok(entry);
            }
        } else if !text.trim().is_empty() {
            return Ok(text);
        }
    }
    Err(format!("无法获取包 {} 的 DESCRIPTION 元数据", package))
}

/// 读取单个依赖元数据 URL；非成功状态和非 UTF-8 返回 `None`，由调用方继续尝试其它候选。
async fn fetch_dependency_text(
    client: &reqwest::Client,
    url: &str,
    cancelled: &AtomicBool,
    budget: &RequestBudget,
    deadline: Instant,
) -> Result<Option<String>, String> {
    let parsed = url::Url::parse(url).map_err(|_| "依赖元数据 URL 无效".to_string())?;
    let host = parsed
        .host_str()
        .ok_or_else(|| "依赖元数据主机无效".to_string())?;
    // 复用轮次内的主机限流器，许可持续到响应体读取结束。
    let _host_permit = budget.acquire_host(host, cancelled, deadline).await?;
    budget.try_acquire()?;
    let mut resp = match await_or_stop(client.get(url).send(), cancelled, budget, deadline).await? {
        Ok(resp) => resp,
        Err(_) => return Ok(None),
    };
    if !resp.status().is_success() {
        return Ok(None);
    }
    // 依赖路径上限见 limits::MAX_DEPENDENCY_METADATA_BYTES（含 Bioc PACKAGES 索引）。
    if resp
        .content_length()
        .is_some_and(|length| length > MAX_DEPENDENCY_METADATA_BYTES as u64)
    {
        return Ok(None);
    }
    let mut body = Vec::new();
    while let Some(chunk) = await_or_stop(resp.chunk(), cancelled, budget, deadline)
        .await?
        .map_err(|error| error.to_string())?
    {
        if body.len().saturating_add(chunk.len()) > MAX_DEPENDENCY_METADATA_BYTES {
            return Err("依赖元数据超过读取限制".to_string());
        }
        body.extend_from_slice(&chunk);
    }
    Ok(String::from_utf8(body).ok())
}

pub(crate) fn extract_packages_index_entry(
    text: &str,
    package: &str,
    version: &str,
) -> Option<String> {
    for entry in text.split("\n\n") {
        let meta = parse_description(entry);
        let Some(entry_package) = meta.get("package") else {
            continue;
        };
        if !entry_package.eq_ignore_ascii_case(package) {
            continue;
        }
        if !version.is_empty()
            && meta
                .get("version")
                .is_some_and(|entry_version| entry_version != version)
        {
            continue;
        }
        return Some(entry.to_string());
    }
    None
}
