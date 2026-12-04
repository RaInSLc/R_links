use crate::models::DependencyGraph;
use crate::models::SearchResult;

pub(crate) fn retry_roots(graph: &DependencyGraph) -> Vec<SearchResult> {
    graph
        .nodes
        .iter()
        .filter(|node| node.status == "unresolved")
        .map(|node| SearchResult {
            package: node.package.clone(),
            real_name: node.package.clone(),
            source: node.source.clone(),
            repository: node.repository.clone(),
            found: true,
            ..Default::default()
        })
        .collect()
}

/// 只替换原图未解析节点，保留原根、边及深度；本次仅重试元数据，不扩大图。
pub(crate) fn merge_retry(
    mut graph: DependencyGraph,
    recovered: DependencyGraph,
) -> DependencyGraph {
    for node in &mut graph.nodes {
        if node.status != "unresolved" {
            continue;
        }
        if let Some(new) = recovered
            .nodes
            .iter()
            .find(|item| item.package == node.package)
        {
            node.status = new.status.clone();
            node.version = new.version.clone();
            node.direct_dependency_count = new.direct_dependency_count;
            node.heavy_dependency_count = new.heavy_dependency_count;
            node.reason = if new.status == "resolved" && new.direct_dependency_count > 0 {
                "元数据重试成功；新增下游依赖需通过完整检索展开".into()
            } else {
                new.reason.clone()
            };
        }
    }
    graph
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn retry_keeps_graph_identity_and_only_replaces_unresolved_metadata() {
        let mut graph: DependencyGraph = serde_json::from_value(serde_json::json!({
            "roots": ["root"], "edges": [{"from":"root","to":"dep","relation":"Imports","strength":"heavy","depth":1}],
            "nodes": [{"package":"dep","source":"cran","version":"unknown","depth":1,"rootPackages":["root"],
                "directDependencyCount":0,"heavyDependencyCount":0,"status":"unresolved"}],
            "summary":{"totalNodes":1,"totalEdges":1,"heavyNodes":1,"lightNodes":0,"sharedNodes":0}
        }))
        .unwrap();
        assert_eq!(retry_roots(&graph).len(), 1);
        let original = graph.clone();
        graph.nodes[0].status = "resolved".into();
        graph.nodes[0].version = "1.0".into();
        let merged = merge_retry(original.clone(), graph);
        assert_eq!(merged.roots, original.roots);
        assert_eq!(merged.edges, original.edges);
        assert_eq!(merged.nodes[0].depth, 1);
        assert_eq!(merged.nodes[0].version, "1.0");
        assert!(retry_roots(&merged).is_empty());
    }
}
