use crate::models::{DependencyEdge, DependencyNode};
use std::collections::{HashMap, HashSet, VecDeque};

/// 用 worklist 传播根归属，覆盖晚到共享根及环图。
pub(crate) fn propagate_root_packages(
    nodes_map: &mut HashMap<String, DependencyNode>,
    edges: &[DependencyEdge],
) {
    let mut downstream: HashMap<String, Vec<String>> = HashMap::new();
    for edge in edges {
        downstream
            .entry(edge.from.clone())
            .or_default()
            .push(edge.to.clone());
    }
    let mut propagation_queue: VecDeque<String> = nodes_map.keys().cloned().collect();
    let mut propagation_scheduled: HashSet<String> = propagation_queue.iter().cloned().collect();
    while let Some(from) = propagation_queue.pop_front() {
        propagation_scheduled.remove(&from);
        let roots = nodes_map
            .get(&from)
            .map(|node| node.root_packages.clone())
            .unwrap_or_default();
        for to in downstream.get(&from).cloned().unwrap_or_default() {
            let Some(node) = nodes_map.get_mut(&to) else {
                continue;
            };
            let before = node.root_packages.len();
            merge_roots(&mut node.root_packages, roots.clone());
            if before != node.root_packages.len() && propagation_scheduled.insert(to.clone()) {
                propagation_queue.push_back(to);
            }
        }
    }
}

fn merge_roots(target: &mut Vec<String>, roots: Vec<String>) {
    for root in roots {
        if !target.contains(&root) {
            target.push(root);
        }
    }
}
