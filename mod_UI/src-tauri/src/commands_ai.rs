use crate::ai_client::{self, AiChatResult, AiConnectionResult, AiMessage};
use crate::commands_settings_runtime::load_existing_settings_for_runtime;
use crate::models::SearchResult;
use tauri::AppHandle;

fn require_ai_enabled(settings: &crate::models::Settings) -> Result<(), String> {
    if !settings.ai_enabled {
        return Err("AI 助手未启用，请先在「网络设置 → AI 助手」中开启".to_string());
    }
    Ok(())
}

#[tauri::command]
pub(crate) async fn ai_test_connection(app: AppHandle) -> Result<AiConnectionResult, String> {
    let settings = load_existing_settings_for_runtime(&app)?;
    ai_client::test_connection(
        &settings.proxy,
        &settings.ai_endpoint,
        &settings.ai_api_key,
        &settings.ai_model,
    )
    .await
}

#[tauri::command]
pub(crate) async fn ai_chat(
    app: AppHandle,
    messages: Vec<AiMessage>,
) -> Result<AiChatResult, String> {
    let settings = load_existing_settings_for_runtime(&app)?;
    require_ai_enabled(&settings)?;
    ai_client::chat(
        &settings.proxy,
        &settings.ai_endpoint,
        &settings.ai_api_key,
        &settings.ai_model,
        &messages,
        1200,
    )
    .await
}

#[tauri::command]
pub(crate) async fn ai_analyze_search(
    app: AppHandle,
    input: String,
    results: Vec<SearchResult>,
    logs: Vec<String>,
    question: Option<String>,
) -> Result<AiChatResult, String> {
    let settings = load_existing_settings_for_runtime(&app)?;
    require_ai_enabled(&settings)?;
    let question = question.unwrap_or_default();
    let messages =
        ai_client::build_analysis_messages(&input, &results, &logs, question.trim());
    ai_client::chat(
        &settings.proxy,
        &settings.ai_endpoint,
        &settings.ai_api_key,
        &settings.ai_model,
        &messages,
        1200,
    )
    .await
}
