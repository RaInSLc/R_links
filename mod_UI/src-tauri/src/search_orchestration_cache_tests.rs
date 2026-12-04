use crate::models::{PackageCacheEntry, PackageInput};
use crate::search::search_cache::index_cache;

#[test]
fn ordinary_cache_candidate_matches_package_name_case_insensitively() {
    let entry = PackageCacheEntry {
        package_name: "Dplyr".to_string(),
        real_name: "Dplyr".to_string(),
        source: "cran".to_string(),
        version: "1.0.0".to_string(),
        repository: String::new(),
        cached_at: "1".to_string(),
        verified_count: 3,
        up_votes: 0,
        down_votes: 0,
        invalidated: false,
    };
    let mut cache = std::collections::HashMap::new();
    cache.insert("cran:dplyr".to_string(), entry);
    let index = index_cache(&cache);
    let package = PackageInput {
        raw: "dplyr".to_string(),
        name: "dplyr".to_string(),
        version: String::new(),
        source_hint: None,
    };
    let candidate = index
        .get(&package.name.to_ascii_lowercase())
        .and_then(|entries| {
            entries.iter().copied().find(|entry| {
                entry.source == "cran"
                    && entry.package_name.eq_ignore_ascii_case(&package.name)
                    && entry.is_trusted()
                    && (package.version.is_empty() || entry.version == package.version)
            })
        });
    assert_eq!(
        candidate.map(|entry| entry.real_name.as_str()),
        Some("Dplyr")
    );
}
