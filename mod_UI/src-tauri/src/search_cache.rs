use super::*;

pub(crate) fn index_cache(
    cache: &HashMap<String, PackageCacheEntry>,
) -> HashMap<String, Vec<&PackageCacheEntry>> {
    let mut index: HashMap<String, Vec<&PackageCacheEntry>> = HashMap::new();
    for entry in cache.values() {
        let identity = if entry.source == "github" {
            entry.repository.clone()
        } else {
            entry.package_name.to_ascii_lowercase()
        };
        index.entry(identity).or_default().push(entry);
    }
    index
}

pub(crate) fn cache_entry_matches_result(entry: &PackageCacheEntry, result: &SearchResult) -> bool {
    entry.source == result.source
        && entry.version == result.latest_version
        && entry.repository == result.repository
        && entry.real_name.eq_ignore_ascii_case(&result.real_name)
}

pub fn cache_entry_from_result(
    result: &SearchResult,
    existing: Option<&PackageCacheEntry>,
    cached_at: String,
) -> PackageCacheEntry {
    let mut verified_count = 1;
    let mut up_votes = 0;
    let mut down_votes = 0;
    let mut invalidated = false;

    if let Some(entry) = existing {
        if cache_entry_matches_result(entry, result) {
            verified_count = entry.verified_count.saturating_add(1).max(1);
            up_votes = entry.up_votes;
            down_votes = entry.down_votes;
            invalidated = entry.invalidated && entry.down_votes > entry.up_votes;
        }
    }

    PackageCacheEntry {
        package_name: result.real_name.clone(),
        source: result.source.clone(),
        version: result.latest_version.clone(),
        repository: result.repository.clone(),
        real_name: result.real_name.clone(),
        cached_at,
        verified_count,
        up_votes,
        down_votes,
        invalidated,
    }
}

pub fn build_client(settings: &Settings) -> Result<Client, String> {
    let mut builder = Client::builder()
        .user_agent("RLinkModUI/0.1")
        .connect_timeout(Duration::from_secs(15))
        .timeout(Duration::from_secs(30))
        .redirect(reqwest::redirect::Policy::none());
    if !settings.proxy.trim().is_empty() {
        builder = builder.proxy(
            reqwest::Proxy::all(settings.proxy.trim())
                .map_err(|_| "网络代理配置无效".to_string())?,
        );
    }
    builder.build().map_err(|error| error.to_string())
}
pub(crate) fn version_compatible(found: &str, requested: &str) -> bool {
    found == requested
        || (requested.matches('.').count() == 1
            && found
                .strip_prefix(requested)
                .is_some_and(|suffix| suffix.starts_with('.')))
}

pub(crate) fn found_result(
    package: &PackageInput,
    version: &str,
    repository: &str,
    real_name: &str,
    source: &str,
) -> SearchResult {
    let package_name =
        clean_result_package_name(&package.name).unwrap_or_else(|| package.name.clone());
    let latest_version = clean_version(version).unwrap_or_default();
    let source = clean_result_source(source);
    let repository = clean_result_repository(&source, repository).unwrap_or_default();
    let Some(real_name) = clean_result_real_name(&source, real_name, &package_name) else {
        return SearchResult {
            package: package_name.clone(),
            requested_version: package.version.clone(),
            latest_version: String::new(),
            repository: String::new(),
            real_name: package_name,
            source: "none".to_string(),
            found: false,
            message: "结果真实包名无效，已忽略".to_string(),
            status: "notFound".to_string(),
            stage: "final".to_string(),
        };
    };
    SearchResult {
        package: package_name,
        requested_version: package.version.clone(),
        latest_version,
        repository,
        real_name,
        source,
        found: true,
        message: "验证成功".to_string(),
        status: "found".to_string(),
        stage: "final".to_string(),
    }
}

#[cfg(test)]
pub(crate) fn append_bounded_search_result(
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
mod index_tests {
    use super::*;
    #[test]
    fn 索引保留大小写与同名多来源候选() {
        let mut cache = HashMap::new();
        for (source, package, repository) in [
            ("cran", "pkg", ""),
            ("pip", "pkg", "https://pypi.org"),
            ("github", "Scissor", "owner/Scissor"),
            ("github", "scissor", "other/scissor"),
        ] {
            let entry = cache_entry_from_result(
                &SearchResult {
                    package: package.into(),
                    real_name: package.into(),
                    source: source.into(),
                    repository: repository.into(),
                    latest_version: "1.0".into(),
                    found: true,
                    ..Default::default()
                },
                None,
                "1".into(),
            );
            cache.insert(format!("{source}:{package}"), entry);
        }
        let index = index_cache(&cache);
        assert_eq!(index["pkg"].len(), 2);
        assert_eq!(index["owner/Scissor"][0].real_name, "Scissor");
        assert!(!index.contains_key("owner/scissor"));
    }

    #[test]
    fn ordinary_cache_index_is_case_insensitive_but_github_keeps_identity() {
        let mut cache = HashMap::new();
        for (source, package, repository) in [
            ("cran", "Dplyr", ""),
            ("bioc", "GSVA", ""),
            ("github", "Scissor", "owner/Scissor"),
        ] {
            let entry = cache_entry_from_result(
                &SearchResult {
                    package: package.into(),
                    real_name: package.into(),
                    source: source.into(),
                    repository: repository.into(),
                    latest_version: "1.0".into(),
                    found: true,
                    ..Default::default()
                },
                None,
                "1".into(),
            );
            cache.insert(format!("{source}:{package}"), entry);
        }

        let index = index_cache(&cache);
        assert_eq!(index["dplyr"][0].real_name, "Dplyr");
        assert_eq!(index["gsva"][0].real_name, "GSVA");
        assert!(index.contains_key("owner/Scissor"));
        assert!(!index.contains_key("owner/scissor"));
    }
}
