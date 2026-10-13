use crate::logic::{is_valid_package_name, normalize_github_repository};
use crate::models::SearchResult;

/// 结果 `message` 限长统一收敛到 `crate::limits`（512，与前端对齐），
/// 此处仅保留 re-export 以维持既有引用路径不变。
pub(crate) use crate::limits::MAX_RESULT_MESSAGE_CHARS;
pub(crate) const MAX_SEARCH_LOG_CHARS: usize = 512;
pub(crate) const SEARCH_LOG_EMPTY_MESSAGE: &str = "日志内容为空或已被清理";

pub(crate) fn clean_version(value: &str) -> Option<String> {
    let trimmed = value.trim();
    if trimmed.is_empty() || trimmed.len() > 64 {
        return None;
    }
    trimmed
        .chars()
        .all(|character| character.is_ascii_alphanumeric() || matches!(character, '.' | '-' | '_'))
        .then(|| trimmed.to_string())
}

pub(crate) fn clean_result_package_name(value: &str) -> Option<String> {
    let trimmed = value.trim();
    is_valid_package_name(trimmed).then(|| trimmed.to_string())
}

pub(crate) fn clean_result_real_name(source: &str, value: &str, fallback: &str) -> Option<String> {
    match clean_result_package_name(value) {
        Some(real_name) => Some(real_name),
        None if source == "github" => None,
        None => Some(fallback.to_string()),
    }
}

/// 仓库字段清洗模式：emit 路径从严（未知来源仅允许空仓库、cran 不认 `archive`
/// 简写），脚本生成路径从宽（允许 `archive` 简写与受限的未知来源仓库）。
/// 两套语义此前是两份近乎重复的实现，现收敛为单一核心 + 参数化差异。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum RepositoryCleanMode {
    /// 结果发射（emit）前的清洗：从严。
    Emit,
    /// 脚本生成前的清洗：从宽（需接受 `repository == "archive"` 的归档简写）。
    Generate,
}

/// emit 路径入口（保持既有签名与语义不变）。
pub(crate) fn clean_result_repository(source: &str, value: &str) -> Option<String> {
    clean_result_repository_with(source, value, RepositoryCleanMode::Emit)
}

/// 脚本生成路径入口（供 `result_validation` 调用，替代其本地重复实现）。
pub(crate) fn clean_result_repository_for_generation(
    source: &str,
    value: &str,
) -> Option<String> {
    clean_result_repository_with(source, value, RepositoryCleanMode::Generate)
}

fn clean_result_repository_with(
    source: &str,
    value: &str,
    mode: RepositoryCleanMode,
) -> Option<String> {
    let trimmed = value.trim();
    match source {
        "github" => {
            if trimmed.is_empty() {
                Some(String::new())
            } else {
                normalize_github_repository(trimmed)
            }
        }
        "biocGit" => {
            if trimmed.is_empty() || is_valid_bioc_version(trimmed) {
                Some(trimmed.to_string())
            } else {
                None
            }
        }
        "r-forge" => {
            if trimmed.is_empty()
                || matches!(
                    trimmed,
                    "https://R-Forge.R-project.org" | "http://R-Forge.R-project.org"
                )
            {
                Some(trimmed.to_string())
            } else {
                None
            }
        }
        "cran" => {
            if trimmed.is_empty()
                || (mode == RepositoryCleanMode::Generate && trimmed == "archive")
                || (trimmed.starts_with("https://cran.r-project.org/src/contrib/Archive/")
                    && trimmed.ends_with(".tar.gz"))
            {
                Some(trimmed.to_string())
            } else {
                None
            }
        }
        "cran-binary" => {
            if trimmed.starts_with("https://packagemanager.posit.co/") && trimmed.ends_with("/") {
                Some(trimmed.to_string())
            } else {
                None
            }
        }
        _ => match mode {
            RepositoryCleanMode::Emit => trimmed.is_empty().then(String::new),
            RepositoryCleanMode::Generate => {
                if trimmed.len() <= crate::models::MAX_FIELD_CHARS
                    && !trimmed.chars().any(char::is_control)
                {
                    Some(trimmed.to_string())
                } else {
                    None
                }
            }
        },
    }
}

pub(crate) fn clean_result_source(value: &str) -> String {
    match value.trim() {
        "cran" | "cran-binary" | "bioc" | "biocGit" | "github" | "r-forge" | "none" => {
            value.trim().to_string()
        }
        _ => "none".to_string(),
    }
}

pub(crate) fn sanitize_result_message(value: &str) -> String {
    value
        .trim()
        .chars()
        .filter(|character| !character.is_control())
        .take(MAX_RESULT_MESSAGE_CHARS)
        .collect()
}

pub(crate) fn sanitize_log_message(value: &str) -> String {
    let message = value
        .trim()
        .chars()
        .filter(|character| !character.is_control())
        .take(MAX_SEARCH_LOG_CHARS)
        .collect::<String>();
    if message.is_empty() {
        SEARCH_LOG_EMPTY_MESSAGE.to_string()
    } else {
        message
    }
}

pub(crate) fn sanitize_search_result_for_emit(mut result: SearchResult) -> SearchResult {
    let fallback_package = clean_result_package_name(&result.package).unwrap_or_default();
    result.package = fallback_package.clone();
    result.requested_version = clean_version(&result.requested_version).unwrap_or_default();
    result.latest_version = clean_version(&result.latest_version).unwrap_or_default();
    result.source = clean_result_source(&result.source);
    result.repository =
        clean_result_repository(&result.source, &result.repository).unwrap_or_default();
    result.real_name = clean_result_package_name(&result.real_name).unwrap_or(fallback_package);
    result.message = sanitize_result_message(&result.message);
    if result.status.is_empty() {
        result.status = if result.found {
            "found".to_string()
        } else {
            "notFound".to_string()
        };
    }
    result.status = sanitize_log_message(&result.status);
    result.stage = match result.stage.as_str() {
        "queued" | "cacheHit" | "searching" | "retrying" | "final" => result.stage,
        _ => "final".to_string(),
    };
    if result.found && !is_trusted_emit_result(&result) {
        result.found = false;
        result.latest_version.clear();
        result.repository.clear();
        result.source = "none".to_string();
        result.message = "结果字段无效，已忽略".to_string();
    }
    result
}

fn is_trusted_emit_result(result: &SearchResult) -> bool {
    if result.package.is_empty()
        || result.real_name.is_empty()
        || (result.latest_version.is_empty() && result.source != "github")
    {
        return false;
    }

    match result.source.as_str() {
        "cran" => {
            result.repository.is_empty()
                || (result
                    .repository
                    .starts_with("https://cran.r-project.org/src/contrib/Archive/")
                    && result.repository.ends_with(".tar.gz"))
        }
        "cran-binary" => !result.repository.is_empty() && result.repository.starts_with("https://"),
        "bioc" => result.repository.is_empty(),
        "biocGit" => !result.repository.is_empty(),
        "github" => github_emit_identity_matches(result),
        "r-forge" => matches!(
            result.repository.as_str(),
            "https://R-Forge.R-project.org" | "http://R-Forge.R-project.org"
        ),
        _ => false,
    }
}

fn github_emit_identity_matches(result: &SearchResult) -> bool {
    if result.repository.is_empty() {
        return false;
    }
    if normalize_github_repository(&result.package)
        .as_deref()
        .is_some_and(|repository| repository.eq_ignore_ascii_case(&result.repository))
    {
        return true;
    }
    result.real_name.eq_ignore_ascii_case(&result.package)
        || result
            .repository
            .rsplit('/')
            .next()
            .is_some_and(|repo| repo.eq_ignore_ascii_case(&result.real_name))
}

pub(crate) fn is_valid_bioc_version(value: &str) -> bool {
    let parts = value.split('.').collect::<Vec<_>>();
    parts.len() == 2
        && parts.iter().all(|part| {
            !part.is_empty() && part.chars().all(|character| character.is_ascii_digit())
        })
}

#[cfg(test)]
fn append_bounded_search_result(
    results: &mut Vec<SearchResult>,
    result: SearchResult,
    limit: usize,
) -> bool {
    if results.len() >= limit {
        return false;
    }
    results.push(result);
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sanitize_search_result_for_emit_strips_control_chars_from_message() {
        let result = sanitize_search_result_for_emit(SearchResult {
            package: "dplyr".to_string(),
            requested_version: String::new(),
            latest_version: "1.1.0".to_string(),
            repository: String::new(),
            real_name: "dplyr".to_string(),
            source: "cran".to_string(),
            found: true,
            message: format!("ok\n{}", "x".repeat(MAX_RESULT_MESSAGE_CHARS + 20)),
            status: "found".to_string(),
            stage: "final".to_string(),
        });
        assert!(!result.message.contains('\n'));
        assert!(result.message.len() <= MAX_RESULT_MESSAGE_CHARS);
    }

    #[test]
    fn sanitize_search_result_for_emit_marks_invalid_cran_as_not_found() {
        let result = sanitize_search_result_for_emit(SearchResult {
            package: "dplyr".to_string(),
            requested_version: String::new(),
            latest_version: String::new(),
            repository: String::new(),
            real_name: "dplyr".to_string(),
            source: "cran".to_string(),
            found: true,
            message: "ok".to_string(),
            status: "found".to_string(),
            stage: "final".to_string(),
        });
        assert!(!result.found);
        assert_eq!(result.source, "none");
    }

    #[test]
    fn sanitize_search_result_for_emit_keeps_cran_archive_tarball() {
        let result = sanitize_search_result_for_emit(SearchResult {
            package: "fastshap".to_string(),
            requested_version: String::new(),
            latest_version: "0.1.1".to_string(),
            repository:
                "https://cran.r-project.org/src/contrib/Archive/fastshap/fastshap_0.1.1.tar.gz"
                    .to_string(),
            real_name: "fastshap".to_string(),
            source: "cran".to_string(),
            found: true,
            message: "Archive".to_string(),
            status: "found".to_string(),
            stage: "final".to_string(),
        });

        assert!(result.found);
        assert_eq!(result.source, "cran");
        assert_eq!(
            result.repository,
            "https://cran.r-project.org/src/contrib/Archive/fastshap/fastshap_0.1.1.tar.gz"
        );
    }

    #[test]
    fn sanitize_search_result_for_emit_rejects_untrusted_github_identity() {
        let result = sanitize_search_result_for_emit(SearchResult {
            package: "not-a-match".to_string(),
            requested_version: String::new(),
            latest_version: "1.0.0".to_string(),
            repository: "owner/repo".to_string(),
            real_name: "something-else".to_string(),
            source: "github".to_string(),
            found: true,
            message: "ok".to_string(),
            status: "found".to_string(),
            stage: "final".to_string(),
        });
        assert!(!result.found);
    }

    #[test]
    fn append_bounded_search_result_respects_limit() {
        let mut results = Vec::new();
        for _ in 0..3 {
            assert!(append_bounded_search_result(
                &mut results,
                SearchResult::default(),
                3
            ));
        }
        assert!(!append_bounded_search_result(
            &mut results,
            SearchResult::default(),
            3
        ));
        assert_eq!(results.len(), 3);
    }

    #[test]
    fn append_bounded_search_result_returns_false_at_limit() {
        let mut results = vec![
            SearchResult::default(),
            SearchResult::default(),
            SearchResult::default(),
        ];
        assert!(!append_bounded_search_result(
            &mut results,
            SearchResult::default(),
            3
        ));
    }

    #[test]
    fn sanitize_log_message_handles_empty() {
        assert_eq!(sanitize_log_message(""), SEARCH_LOG_EMPTY_MESSAGE);
        assert_eq!(sanitize_log_message("   "), SEARCH_LOG_EMPTY_MESSAGE);
    }

    #[test]
    fn sanitize_log_message_strips_control_chars() {
        let result = sanitize_log_message("hello\tworld\n");
        assert_eq!(result, "helloworld");
    }

    #[test]
    fn is_valid_bioc_version_accepts_numeric_dots() {
        assert!(is_valid_bioc_version("3.18"));
        assert!(is_valid_bioc_version("3.99"));
        assert!(!is_valid_bioc_version("3"));
        assert!(!is_valid_bioc_version("3.a"));
        assert!(!is_valid_bioc_version(""));
    }

    #[test]
    fn clean_version_rejects_empty_and_overlong() {
        assert!(clean_version("").is_none());
        assert!(clean_version("   ").is_none());
        assert!(clean_version(&"a".repeat(65)).is_none());
        assert!(clean_version("1.2-3_test").is_some());
        assert!(clean_version("invalid!").is_none());
    }

    #[test]
    fn clean_result_source_normalizes() {
        assert_eq!(clean_result_source("cran"), "cran");
        assert_eq!(clean_result_source(" CRAN "), "none");
        assert_eq!(clean_result_source("unknown"), "none");
        assert_eq!(clean_result_source("biocGit"), "biocGit");
    }

    #[test]
    fn clean_result_repository_validates_github() {
        assert!(clean_result_repository("github", "owner/repo").is_some());
        assert!(clean_result_repository("github", "invalid").is_none());
        assert_eq!(clean_result_repository("github", "").unwrap(), "");
    }

    #[test]
    fn accepts_github_repository_without_description_version() {
        let result = sanitize_search_result_for_emit(SearchResult {
            package: "ggsankey".to_string(),
            requested_version: String::new(),
            latest_version: String::new(),
            repository: "davidsjoberg/ggsankey".to_string(),
            real_name: "ggsankey".to_string(),
            source: "github".to_string(),
            found: true,
            message: "GitHub 仓库已验证，版本待获取".to_string(),
            status: "found".to_string(),
            stage: "final".to_string(),
        });
        assert!(result.found);
        assert_eq!(result.repository, "davidsjoberg/ggsankey");
    }
}
