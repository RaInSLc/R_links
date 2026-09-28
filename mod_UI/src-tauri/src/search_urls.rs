use crate::logic::{is_valid_package_name, normalize_github_repository};
use crate::models::url_has_explicit_port;
use url::Url;

pub(crate) fn validate_search_request_url(value: &str) -> Result<(), String> {
    validate_search_request_url_with_mirror(value, None)
}

pub(crate) fn validate_search_request_url_with_mirror(
    value: &str,
    configured_mirror: Option<&str>,
) -> Result<(), String> {
    let parsed = Url::parse(value).map_err(|_| "检索 URL 无效，已阻止请求".to_string())?;
    if parsed.scheme() != "https"
        || parsed.port().is_some()
        || url_has_explicit_port(value)
        || !parsed.username().is_empty()
        || parsed.password().is_some()
        || parsed.fragment().is_some()
    {
        return Err("检索 URL 不在允许范围内，已阻止请求".to_string());
    }

    let host = parsed
        .host_str()
        .ok_or_else(|| "检索 URL 缺少主机名，已阻止请求".to_string())?;
    let path = parsed.path();
    let allowed = match host {
        "cloud.r-project.org" | "cran.r-project.org" => {
            parsed.query().is_none()
                && (is_allowed_cran_package_path(&parsed) || is_allowed_cran_archive_path(&parsed))
        }
        "packagemanager.posit.co" => parsed.query().is_none() && is_allowed_r_binary_path(&parsed),
        "bioconductor.org" => parsed.query().is_none() && is_allowed_bioc_package_path(&parsed),
        "r-forge.r-project.org" => parsed.query().is_none() && is_allowed_r_forge_path(&parsed),
        "r-universe.dev" => path == "/api/search" && is_allowed_r_universe_query(&parsed),
        "api.github.com" => {
            path == "/search/repositories" && is_allowed_github_search_query(&parsed)
        }
        "raw.githubusercontent.com" => {
            parsed.query().is_none()
                && parsed.path_segments().is_some_and(|segments| {
                    let segments = segments.collect::<Vec<_>>();
                    if segments.len() < 4 {
                        return false;
                    }
                    let owner = segments[0];
                    let repo = segments[1];
                    let branch = segments[2];
                    // 不变量：前置守卫已保证 segments.len() >= 4，
                    // 末段索引必然有效（避免 unwrap，防未来改动守卫时引入 panic）。
                    let file = segments[segments.len() - 1];
                    let subdir_count = segments.len() - 4;

                    let mut repo_path = format!("{owner}/{repo}");
                    if subdir_count > 0 {
                        repo_path.push('/');
                        repo_path.push_str(&segments[3..segments.len() - 1].join("/"));
                    }

                    normalize_github_repository(&repo_path).is_some()
                        && matches!(branch, "HEAD" | "master" | "main" | "devel")
                        && file == "DESCRIPTION"
                })
        }
        _ => configured_mirror.is_some_and(|mirror| {
            let Ok(configured) = Url::parse(mirror) else {
                return false;
            };
            configured.scheme() == "https"
                && configured.host_str() == Some(host)
                && parsed.query().is_none()
                && configured_mirror_path_allows(&configured, &parsed)
        }),
    };

    if allowed {
        Ok(())
    } else {
        Err("检索 URL 不在允许范围内，已阻止请求".to_string())
    }
}

fn configured_mirror_path_allows(configured: &Url, requested: &Url) -> bool {
    let configured_path = configured.path().trim_end_matches('/');
    let requested_path = requested.path();
    let relative_path = if configured_path.is_empty() {
        requested_path
    } else {
        requested_path.strip_prefix(configured_path).unwrap_or("")
    };
    let relative = format!("https://host{}", relative_path);
    let Ok(relative_url) = Url::parse(&relative) else {
        return false;
    };
    is_allowed_cran_package_path(&relative_url) || is_allowed_cran_archive_path(&relative_url)
}

fn is_allowed_cran_package_path(url: &Url) -> bool {
    url.path_segments().is_some_and(|segments| {
        let segments = segments.collect::<Vec<_>>();
        segments.len() == 4
            && segments[0] == "web"
            && segments[1] == "packages"
            && is_valid_search_package_query(segments[2])
            // `index.html` 为包页面，`DESCRIPTION` 为依赖元数据。
            && matches!(segments[3], "index.html" | "DESCRIPTION")
    })
}

fn is_allowed_cran_archive_path(url: &Url) -> bool {
    url.path_segments().is_some_and(|segments| {
        let segments = segments.collect::<Vec<_>>();
        (segments.len() == 4 || segments.len() == 5)
            && segments[0] == "src"
            && segments[1] == "contrib"
            && segments[2] == "Archive"
            && is_valid_search_package_query(segments[3])
            && (segments.len() == 4 || segments[4].is_empty())
    })
}

fn is_allowed_bioc_package_path(url: &Url) -> bool {
    url.path_segments().is_some_and(|segments| {
        let segments = segments.collect::<Vec<_>>();
        if segments.len() < 5
            || segments[0] != "packages"
            || !is_allowed_bioc_release_segment(segments[1])
        {
            return false;
        }
        match segments.as_slice() {
            [_, _, "bioc" | "workflows", "html", file] => is_allowed_bioc_package_file(file),
            [_, _, "data", "annotation" | "experiment", "html", file] => {
                is_allowed_bioc_package_file(file)
            }
            // 依赖元数据：`/packages/{version}/{category}/src/contrib/PACKAGES`
            [_, _, "bioc" | "workflows", "src", "contrib", "PACKAGES"] => true,
            [_, _, "data", "annotation" | "experiment", "src", "contrib", "PACKAGES"] => true,
            _ => false,
        }
    })
}

fn is_allowed_bioc_release_segment(value: &str) -> bool {
    value == "release"
        || value.split_once('.').is_some_and(|(major, minor)| {
            !major.is_empty()
                && !minor.is_empty()
                && major.chars().all(|character| character.is_ascii_digit())
                && minor.chars().all(|character| character.is_ascii_digit())
        })
}

fn is_allowed_bioc_package_file(file: &str) -> bool {
    file.strip_suffix(".html")
        .is_some_and(is_valid_search_package_query)
}

fn is_allowed_r_universe_query(url: &Url) -> bool {
    let mut pairs = url.query_pairs();
    let Some((query_key, query_value)) = pairs.next() else {
        return false;
    };
    if query_key != "q"
        || !query_value
            .as_ref()
            .strip_prefix("package:")
            .is_some_and(is_valid_search_package_query)
    {
        return false;
    }

    let Some((limit_key, limit_value)) = pairs.next() else {
        return false;
    };
    limit_key == "limit" && limit_value == "1" && pairs.next().is_none()
}

fn is_allowed_github_search_query(url: &Url) -> bool {
    let mut pairs = url.query_pairs();
    let Some((query_key, query_value)) = pairs.next() else {
        return false;
    };
    if query_key != "q"
        || !query_value
            .as_ref()
            .strip_suffix(" language:R")
            .is_some_and(is_valid_search_package_query)
    {
        return false;
    }

    let Some((sort_key, sort_value)) = pairs.next() else {
        return false;
    };
    if sort_key != "sort" || sort_value != "stars" {
        return false;
    }

    let Some((page_key, page_value)) = pairs.next() else {
        return false;
    };
    page_key == "per_page" && page_value == "10" && pairs.next().is_none()
}

fn is_valid_search_package_query(value: &str) -> bool {
    !value.contains('/') && is_valid_package_name(value)
}

fn is_allowed_r_forge_path(url: &Url) -> bool {
    url.path() == "/src/contrib/PACKAGES"
}

fn is_allowed_r_binary_path(url: &Url) -> bool {
    let segments = url.path_segments().map(|items| items.collect::<Vec<_>>());
    let Some(segments) = segments else {
        return false;
    };
    segments.len() >= 3
        && segments[0] == "cran"
        && segments.last() == Some(&"PACKAGES")
        && segments.iter().all(|segment| {
            !segment.is_empty()
                && segment.chars().all(|character| {
                    character.is_ascii_alphanumeric() || matches!(character, '.' | '-' | '_' | '+')
                })
        })
}

#[cfg(test)]
mod tests {
    use super::{validate_search_request_url, validate_search_request_url_with_mirror};

    #[test]
    fn accepts_standard_package_path_under_configured_cran_directory() {
        let result = validate_search_request_url_with_mirror(
            "https://mirrors.tuna.tsinghua.edu.cn/CRAN/web/packages/dplyr/index.html",
            Some("https://mirrors.tuna.tsinghua.edu.cn/CRAN/"),
        );
        assert!(result.is_ok());
    }

    #[test]
    fn rejects_paths_outside_configured_cran_directory() {
        let result = validate_search_request_url_with_mirror(
            "https://mirrors.tuna.tsinghua.edu.cn/other/web/packages/dplyr/index.html",
            Some("https://mirrors.tuna.tsinghua.edu.cn/CRAN/"),
        );
        assert!(result.is_err());
    }

    #[test]
    fn accepts_dependency_metadata_paths() {
        assert!(validate_search_request_url(
            "https://cloud.r-project.org/web/packages/dplyr/DESCRIPTION"
        )
        .is_ok());
        assert!(validate_search_request_url(
            "https://bioconductor.org/packages/release/bioc/src/contrib/PACKAGES"
        )
        .is_ok());
        assert!(validate_search_request_url(
            "https://bioconductor.org/packages/3.18/data/annotation/src/contrib/PACKAGES"
        )
        .is_ok());
        assert!(validate_search_request_url(
            "https://raw.githubusercontent.com/cran/dplyr/master/DESCRIPTION"
        )
        .is_ok());
        assert!(validate_search_request_url(
            "https://raw.githubusercontent.com/owner/repo/devel/DESCRIPTION"
        )
        .is_ok());
    }

    #[test]
    fn still_rejects_unrelated_paths_on_allowed_hosts() {
        assert!(validate_search_request_url(
            "https://bioconductor.org/packages/release/bioc/src/contrib/INDEX"
        )
        .is_err());
        assert!(validate_search_request_url(
            "https://raw.githubusercontent.com/cran/dplyr/master/README.md"
        )
        .is_err());
        assert!(
            validate_search_request_url("https://cloud.r-project.org/web/packages/dplyr/NEWS")
                .is_err()
        );
    }
}
