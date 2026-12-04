use crate::{
    logic,
    models::{SearchResponse, Settings},
    search, search_multi,
    state::SearchState,
};
use tauri::{AppHandle, State};
#[tauri::command]
pub(crate) async fn retry_dependency_nodes(
    app: AppHandle,
    state: State<'_, SearchState>,
    run_id: u64,
    graph: crate::models::DependencyGraph,
) -> Result<crate::models::DependencyGraph, String> {
    if graph.nodes.len() > 500 || graph.edges.len() > 5000 {
        return Err("依赖图超过局部重试限制".into());
    }
    let run = state.try_begin(run_id)?;
    let existing = crate::commands_settings_runtime::load_existing_settings_for_runtime(&app)?;
    let mut settings = existing;
    settings.max_dependency_depth = 0;
    settings.use_cache = false;
    let roots = crate::dependency_retry::retry_roots(&graph);
    for root in &roots {
        if !crate::logic::is_valid_package_name(&root.package)
            || !matches!(
                root.source.as_str(),
                "cran" | "bioc" | "biocGit" | "github" | "none"
            )
        {
            return Err("依赖节点身份无效".into());
        }
        if root.source == "github"
            && crate::logic::normalize_github_repository(&root.repository).is_none()
            && !root.package.contains('/')
        {
            return Err("GitHub 依赖缺少仓库身份，请重新检索".into());
        }
    }
    settings.max_dependency_nodes = roots.len().max(1);
    let client = search::build_client(&settings)?;
    let budget = search::RequestBudget::new(100);
    let cache = search::RoundTextCache::new();
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(30);
    let recovered = search::await_or_stop(
        crate::dependency::resolve_dependencies(
            &app,
            &client,
            &roots,
            &settings,
            run.cancelled(),
            &budget,
            deadline,
            &cache,
        ),
        run.cancelled(),
        &budget,
        deadline,
    )
    .await??;
    if run.cancelled().load(std::sync::atomic::Ordering::SeqCst) {
        return Err("依赖重试已停止".into());
    }
    Ok(crate::dependency_retry::merge_retry(graph, recovered))
}
#[tauri::command]
pub(crate) fn stop_search(state: State<'_, SearchState>, run_id: u64) -> bool {
    state.request_stop(run_id)
}
#[tauri::command]
pub(crate) fn pause_search(state: State<'_, SearchState>, run_id: u64) -> bool {
    state.set_paused(run_id, true)
}
#[tauri::command]
pub(crate) fn resume_search(state: State<'_, SearchState>, run_id: u64) -> bool {
    state.set_paused(run_id, false)
}
#[tauri::command]
pub(crate) fn cancel_search_package(
    state: State<'_, SearchState>,
    run_id: u64,
    package: String,
) -> bool {
    state.cancel_package(run_id, &package)
}
#[tauri::command]
pub(crate) async fn start_search(
    app: AppHandle,
    state: State<'_, SearchState>,
    run_id: u64,
    input: String,
    settings: Settings,
) -> Result<SearchResponse, String> {
    logic::validate_input_size(&input)?;
    let run = state.try_begin(run_id)?;
    let existing = crate::commands_settings_runtime::load_existing_settings_for_runtime(&app)?;
    let settings = crate::commands_settings_runtime::merge_runtime_settings(settings, &existing)?;
    let result =
        search::search_packages(&app, run_id, run.cancelled(), &state, &input, &settings).await;
    drop(run);
    result
}
#[tauri::command]
pub(crate) async fn start_binary_search(
    app: AppHandle,
    state: State<'_, SearchState>,
    run_id: u64,
    input: String,
    settings: Settings,
    mirror: String,
) -> Result<SearchResponse, String> {
    logic::validate_input_size(&input)?;
    let run = state.try_begin(run_id)?;
    let existing = crate::commands_settings_runtime::load_existing_settings_for_runtime(&app)?;
    let settings = crate::commands_settings_runtime::merge_runtime_settings(settings, &existing)?;
    let result = search::search_binary_packages(
        &app,
        run_id,
        run.cancelled(),
        &state,
        &input,
        &settings,
        &mirror,
    )
    .await;
    drop(run);
    result
}
#[tauri::command]
pub(crate) async fn search_multi_ecosystem(
    app: AppHandle,
    state: State<'_, SearchState>,
    run_id: u64,
    input: String,
    ecosystem: String,
    settings: Settings,
) -> Result<SearchResponse, String> {
    logic::validate_input_size(&input)?;
    let run = state.try_begin(run_id)?;
    let existing = crate::commands_settings_runtime::load_existing_settings_for_runtime(&app)?;
    let settings = crate::commands_settings_runtime::merge_runtime_settings(settings, &existing)?;
    let result = search_multi::search(
        &app,
        run_id,
        run.cancelled(),
        &state,
        &input,
        &ecosystem,
        &settings.pip_index,
        &settings.conda_channels,
        &settings,
    )
    .await;
    drop(run);
    result
}
