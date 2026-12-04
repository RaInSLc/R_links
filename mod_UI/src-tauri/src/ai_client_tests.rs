use super::*;
use crate::models::SearchResult;

#[test]
fn normalizes_endpoint_variants() {
    assert_eq!(
        normalize_ai_endpoint("http://127.0.0.1:7864").unwrap(),
        "http://127.0.0.1:7864/v1"
    );
    assert_eq!(
        normalize_ai_endpoint("http://127.0.0.1:7864/v1/").unwrap(),
        "http://127.0.0.1:7864/v1"
    );
    assert_eq!(
        normalize_ai_endpoint("https://api.example.com/v1/chat/completions").unwrap(),
        "https://api.example.com/v1"
    );
    assert_eq!(
        normalize_ai_endpoint("https://api.example.com/v1/models").unwrap(),
        "https://api.example.com/v1"
    );
}

#[test]
fn rejects_unsafe_endpoints() {
    assert!(normalize_ai_endpoint("").is_err());
    assert!(normalize_ai_endpoint("ftp://127.0.0.1/v1").is_err());
    assert_eq!(
        normalize_ai_endpoint("http://10.0.0.80:7864/v1").unwrap(),
        "http://10.0.0.80:7864/v1"
    );
    assert!(normalize_ai_endpoint("http://user:pass@127.0.0.1/v1").is_err());
    assert!(normalize_ai_endpoint("http://127.0.0.1/v1?x=1").is_err());
    assert!(normalize_ai_endpoint("http://127.0.0.1/v1/../admin").is_err());
    for path in ["%2e%2e", ".%2E", "%2e."] {
        assert!(normalize_ai_endpoint(&format!("http://127.0.0.1/v1/{path}/admin")).is_err());
    }
}

#[test]
fn validates_key_and_model() {
    assert_eq!(validate_ai_key(" wbk_test ").unwrap(), "wbk_test");
    assert!(validate_ai_key("bad key").is_err());
    assert_eq!(validate_ai_model("gpt-4o-mini").unwrap(), "gpt-4o-mini");
    assert_eq!(
        validate_ai_model("org/model:latest").unwrap(),
        "org/model:latest"
    );
    assert!(validate_ai_model("模型").is_err());
}

#[test]
fn builds_bounded_analysis_messages() {
    let results = vec![SearchResult {
        package: "dplyr".to_string(),
        requested_version: String::new(),
        latest_version: "1.1.4".to_string(),
        repository: "https://cran.r-project.org".to_string(),
        real_name: "dplyr".to_string(),
        source: "cran".to_string(),
        found: true,
        message: "验证成功".to_string(),
        status: "found".to_string(),
        stage: "cran".to_string(),
    }];
    let logs = vec!["检索开始".to_string(), "命中 CRAN".to_string()];
    let messages = build_analysis_messages("dplyr", &results, &logs, "如何安装？");
    assert_eq!(messages.len(), 2);
    assert_eq!(messages[0].role, "system");
    assert!(messages[1].content.contains("dplyr"));
    assert!(messages[1].content.contains("如何安装？"));
    assert!(messages[1].content.len() <= MAX_AI_PROMPT_CHARS);
}

#[test]
fn extracts_choice_text_from_common_payloads() {
    let direct = serde_json::json!({"choices":[{"message":{"content":"ok"}}]});
    assert_eq!(extract_chat_text(&direct).unwrap(), "ok");
    let parts = serde_json::json!({"choices":[{"message":{"content":[{"type":"text","text":"a"},{"type":"text","text":"b"}]}}]});
    assert_eq!(extract_chat_text(&parts).unwrap(), "ab");
    let legacy = serde_json::json!({"choices":[{"text":"legacy"}]});
    assert_eq!(extract_chat_text(&legacy).unwrap(), "legacy");
    assert!(extract_chat_text(&serde_json::json!({"choices":[]})).is_none());
}
