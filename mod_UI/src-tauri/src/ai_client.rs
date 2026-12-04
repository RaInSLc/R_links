use crate::models::SearchResult;
use futures_util::StreamExt;
use reqwest::redirect::Policy;
use reqwest::Client;
use serde::{Deserialize, Serialize};
use std::time::{Duration, Instant};

pub(crate) const MAX_AI_ENDPOINT_CHARS: usize = 2048;
pub(crate) const MAX_AI_KEY_CHARS: usize = 1024;
pub(crate) const MAX_AI_MODEL_CHARS: usize = 200;
pub(crate) const MAX_AI_MESSAGES: usize = 40;
pub(crate) const MAX_AI_MESSAGE_CHARS: usize = 20_000;
pub(crate) const MAX_AI_PROMPT_CHARS: usize = 60_000;
pub(crate) const MAX_AI_RESPONSE_BYTES: usize = 1024 * 1024;
pub(crate) const MAX_AI_OUTPUT_CHARS: usize = 20_000;
pub(crate) const AI_MAX_RESULTS: usize = 80;
pub(crate) const AI_MAX_LOGS: usize = 40;

const AI_CONNECT_TIMEOUT: Duration = Duration::from_secs(10);
const AI_REQUEST_TIMEOUT: Duration = Duration::from_secs(90);

pub(crate) const DEFAULT_AI_ENDPOINT: &str = "http://127.0.0.1:7864/v1";

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AiMessage {
    pub role: String,
    pub content: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AiChatResult {
    pub content: String,
    pub model: String,
    pub latency_ms: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AiConnectionResult {
    pub success: bool,
    pub message: String,
    pub endpoint: String,
    pub models: Vec<String>,
    pub latency_ms: u64,
}

/// 规范化 OpenAI 兼容接口地址，返回用于拼接 `/models` 与 `/chat/completions` 的基地址。
///
/// 仅允许 http/https；HTTP 由用户自行选择，便于内网模型服务和本地模型服务。
/// 不保留查询参数、片段或凭据，避免密钥出现在日志或错误信息中。
pub(crate) fn normalize_ai_endpoint(value: &str) -> Result<String, String> {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        return Err("AI 接口地址不能为空".to_string());
    }
    if trimmed.len() > MAX_AI_ENDPOINT_CHARS || trimmed.chars().any(char::is_control) {
        return Err(format!(
            "AI 接口地址过长或包含控制字符，最多允许 {MAX_AI_ENDPOINT_CHARS} 字节"
        ));
    }
    if !trimmed.contains("://") {
        return Err("AI 接口地址必须以 http:// 或 https:// 开头".to_string());
    }
    // URL 解析会折叠上级路径，必须在规范化前检查原始路径段。
    let raw_address = trimmed.split("://").nth(1).unwrap_or_default();
    let raw_path = raw_address.split(['?', '#']).next().unwrap_or_default();
    if raw_path
        .split(['/', '\\'])
        .skip(1)
        .any(|segment| segment.to_ascii_lowercase().replace("%2e", ".") == "..")
    {
        return Err("AI 接口地址不允许包含上级路径".to_string());
    }
    let parsed = url::Url::parse(trimmed).map_err(|_| "AI 接口地址格式无效".to_string())?;
    if !matches!(parsed.scheme(), "http" | "https") {
        return Err("AI 接口仅支持 http 或 https".to_string());
    }
    if !parsed.username().is_empty() || parsed.password().is_some() {
        return Err("AI 接口地址不允许包含用户名或密码".to_string());
    }
    if parsed.query().is_some() || parsed.fragment().is_some() {
        return Err("AI 接口地址不允许包含查询参数或片段".to_string());
    }
    let host = parsed
        .host_str()
        .ok_or_else(|| "AI 接口地址缺少主机名".to_string())?;
    let mut path = parsed.path().trim_end_matches('/').to_string();
    if path.ends_with("/chat/completions") {
        path.truncate(path.len() - "/chat/completions".len());
    } else if path.ends_with("/models") {
        path.truncate(path.len() - "/models".len());
    }
    let path = path.trim_end_matches('/');
    let base_path = if path.is_empty() {
        "/v1".to_string()
    } else {
        path.to_string()
    };
    if base_path.split('/').any(|segment| segment == "..") {
        return Err("AI 接口地址不允许包含上级路径".to_string());
    }
    let port = parsed
        .port()
        .map(|value| format!(":{value}"))
        .unwrap_or_default();
    Ok(format!(
        "{}://{}{}{}",
        parsed.scheme(),
        host,
        port,
        base_path
    ))
}

pub(crate) fn validate_ai_key(value: &str) -> Result<String, String> {
    let trimmed = value.trim();
    if trimmed.len() > MAX_AI_KEY_CHARS {
        return Err(format!(
            "AI 密钥长度超过限制，最多允许 {MAX_AI_KEY_CHARS} 字节"
        ));
    }
    if trimmed
        .chars()
        .any(|character| !character.is_ascii_graphic())
    {
        return Err("AI 密钥只能包含可见 ASCII 字符，不能包含空白".to_string());
    }
    Ok(trimmed.to_string())
}

pub(crate) fn validate_ai_model(value: &str) -> Result<String, String> {
    let trimmed = value.trim();
    if trimmed.len() > MAX_AI_MODEL_CHARS {
        return Err(format!(
            "AI 模型名称过长，最多允许 {MAX_AI_MODEL_CHARS} 字节"
        ));
    }
    if trimmed
        .chars()
        .any(|character| !(character.is_ascii_alphanumeric() || "._:/@-".contains(character)))
    {
        return Err("AI 模型名称只能包含字母、数字和 . _ : / @ -".to_string());
    }
    Ok(trimmed.to_string())
}

fn build_client(proxy: &str) -> Result<Client, String> {
    let mut builder = Client::builder()
        .user_agent("RLinkModUI/ai")
        .connect_timeout(AI_CONNECT_TIMEOUT)
        .timeout(AI_REQUEST_TIMEOUT)
        .redirect(Policy::none());
    if !proxy.trim().is_empty() {
        builder = builder
            .proxy(reqwest::Proxy::all(proxy.trim()).map_err(|_| "网络代理设置无效".to_string())?);
    }
    builder.build().map_err(|error| error.to_string())
}

async fn read_limited(response: reqwest::Response, limit: usize) -> Result<Vec<u8>, String> {
    if let Some(length) = response.content_length() {
        if length as usize > limit {
            return Err("AI 响应超过大小上限".to_string());
        }
    }
    let mut stream = response.bytes_stream();
    let mut output = Vec::new();
    while let Some(chunk) = stream.next().await {
        let chunk = chunk.map_err(|error| format!("读取 AI 响应失败: {error}"))?;
        if output.len() + chunk.len() > limit {
            return Err("AI 响应超过大小上限".to_string());
        }
        output.extend_from_slice(&chunk);
    }
    Ok(output)
}

fn sanitize_text(value: &str, limit: usize) -> String {
    let filtered: String = value
        .chars()
        .filter(|character| !character.is_control() || matches!(character, '\n' | '\t'))
        .collect();
    filtered.chars().take(limit).collect()
}

fn require_config(endpoint: &str, model: &str) -> Result<(String, String), String> {
    let normalized = normalize_ai_endpoint(endpoint)?;
    let model = validate_ai_model(model)?;
    if model.is_empty() {
        return Err("请先配置 AI 模型名称，可在设置页测试连接后选择模型".to_string());
    }
    Ok((normalized, model))
}

fn auth_request(request: reqwest::RequestBuilder, api_key: &str) -> reqwest::RequestBuilder {
    if api_key.trim().is_empty() {
        request
    } else {
        request.bearer_auth(api_key.trim())
    }
}

fn extract_chat_text(value: &serde_json::Value) -> Option<String> {
    let choices = value.get("choices")?.as_array()?;
    let choice = choices.first()?;
    if let Some(content) = choice
        .get("message")
        .and_then(|message| message.get("content"))
    {
        if let Some(text) = content.as_str() {
            return Some(text.to_string());
        }
        if let Some(parts) = content.as_array() {
            let joined = parts
                .iter()
                .filter_map(|part| part.get("text").and_then(|text| text.as_str()))
                .collect::<Vec<_>>()
                .join("");
            if !joined.is_empty() {
                return Some(joined);
            }
        }
    }
    choice
        .get("text")
        .and_then(|text| text.as_str())
        .map(str::to_string)
}

pub(crate) async fn chat(
    proxy: &str,
    endpoint: &str,
    api_key: &str,
    model: &str,
    messages: &[AiMessage],
    max_tokens: u32,
) -> Result<AiChatResult, String> {
    let (endpoint, model) = require_config(endpoint, model)?;
    if messages.is_empty() || messages.len() > MAX_AI_MESSAGES {
        return Err(format!("AI 消息数量必须在 1 到 {MAX_AI_MESSAGES} 之间"));
    }
    let mut total = 0usize;
    for message in messages {
        if !matches!(message.role.as_str(), "system" | "user" | "assistant") {
            return Err("AI 消息角色无效".to_string());
        }
        if message.content.trim().is_empty() {
            return Err("AI 消息内容不能为空".to_string());
        }
        if message.content.len() > MAX_AI_MESSAGE_CHARS {
            return Err(format!("单条 AI 消息最多允许 {MAX_AI_MESSAGE_CHARS} 字节"));
        }
        total += message.content.len();
    }
    if total > MAX_AI_PROMPT_CHARS {
        return Err(format!("AI 提示内容超过 {MAX_AI_PROMPT_CHARS} 字节上限"));
    }

    let body = serde_json::json!({
        "model": model,
        "messages": messages,
        "temperature": 0.2,
        "max_tokens": max_tokens.clamp(64, 4096),
        "stream": false,
    });
    let client = build_client(proxy)?;
    let url = format!("{endpoint}/chat/completions");
    let started = Instant::now();
    let response = auth_request(client.post(&url), api_key)
        .header("Accept", "application/json")
        .json(&body)
        .send()
        .await
        .map_err(|error| format!("AI 接口请求失败: {error}"))?;
    let status = response.status();
    let bytes = read_limited(response, MAX_AI_RESPONSE_BYTES).await?;
    let text = String::from_utf8_lossy(&bytes).to_string();
    if !status.is_success() {
        return Err(format!(
            "AI 接口返回 HTTP {}: {}",
            status.as_u16(),
            sanitize_text(&text, 300)
        ));
    }
    let parsed: serde_json::Value =
        serde_json::from_str(&text).map_err(|_| "AI 接口返回的不是有效 JSON".to_string())?;
    if let Some(error) = parsed
        .get("error")
        .and_then(|value| value.get("message"))
        .and_then(|value| value.as_str())
    {
        return Err(format!("AI 接口错误: {}", sanitize_text(error, 300)));
    }
    let content = extract_chat_text(&parsed)
        .ok_or_else(|| "AI 接口响应缺少 choices.message.content".to_string())?;
    let content = sanitize_text(content.trim(), MAX_AI_OUTPUT_CHARS);
    if content.is_empty() {
        return Err("AI 返回内容为空".to_string());
    }
    Ok(AiChatResult {
        content,
        model,
        latency_ms: started.elapsed().as_millis() as u64,
    })
}

pub(crate) async fn test_connection(
    proxy: &str,
    endpoint: &str,
    api_key: &str,
    model: &str,
) -> Result<AiConnectionResult, String> {
    let normalized = normalize_ai_endpoint(endpoint)?;
    let model = validate_ai_model(model)?;
    let client = build_client(proxy)?;
    let started = Instant::now();
    let url = format!("{normalized}/models");
    let response = auth_request(client.get(&url), api_key)
        .header("Accept", "application/json")
        .send()
        .await
        .map_err(|error| format!("无法连接 AI 接口: {error}"))?;
    let status = response.status();
    let bytes = read_limited(response, MAX_AI_RESPONSE_BYTES).await?;
    let text = String::from_utf8_lossy(&bytes).to_string();
    if !status.is_success() {
        let detail = sanitize_text(&text, 200);
        return Ok(AiConnectionResult {
            success: false,
            message: format!("模型列表接口返回 HTTP {}：{}", status.as_u16(), detail),
            endpoint: normalized,
            models: Vec::new(),
            latency_ms: started.elapsed().as_millis() as u64,
        });
    }
    let parsed: serde_json::Value = serde_json::from_str(&text).unwrap_or(serde_json::Value::Null);
    let mut models: Vec<String> = parsed
        .get("data")
        .and_then(|value| value.as_array())
        .map(|items| {
            items
                .iter()
                .filter_map(|item| item.get("id").and_then(|value| value.as_str()))
                .map(|value| sanitize_text(value, 120))
                .filter(|value| !value.is_empty())
                .take(100)
                .collect()
        })
        .unwrap_or_default();
    models.sort();
    models.dedup();
    let message = if models.is_empty() && model.is_empty() {
        "接口可访问，但未返回模型列表；请手动填写模型名称".to_string()
    } else if models.is_empty() {
        format!("接口可访问，将使用已配置模型 {model}")
    } else {
        format!("连接成功，发现 {} 个模型", models.len())
    };
    Ok(AiConnectionResult {
        success: true,
        message,
        endpoint: normalized,
        models,
        latency_ms: started.elapsed().as_millis() as u64,
    })
}

fn truncate_chars(value: &str, limit: usize) -> String {
    value.chars().take(limit).collect()
}

/// 构造检索分析提示。结果与日志在进入模型前做硬性截断，避免超长上下文和提示注入放大。
pub(crate) fn build_analysis_messages(
    input: &str,
    results: &[SearchResult],
    logs: &[String],
    question: &str,
) -> Vec<AiMessage> {
    let system = "你是 R 包安装与依赖排障助手。根据提供的检索结果给出简洁、可执行的结论。\
要求：先指出未找到或异常的包及可能原因；再给出推荐安装方式与注意事项；\
不要编造未提供的版本号或仓库地址；使用中文 Markdown 列表。";
    let mut user = String::new();
    user.push_str("## 任务\n");
    user.push_str(if question.trim().is_empty() {
        "请分析当前检索结果，说明哪些包可以直接安装、哪些需要额外处理，并给出下一步命令建议。\n"
    } else {
        question.trim()
    });
    user.push_str("\n\n## 输入包列表\n");
    let input_text = truncate_chars(input.trim(), 6_000);
    user.push_str(if input_text.is_empty() {
        "（无）"
    } else {
        &input_text
    });
    user.push_str("\n\n## 检索结果\n");
    if results.is_empty() {
        user.push_str("（无检索结果）\n");
    } else {
        for result in results.iter().take(AI_MAX_RESULTS) {
            user.push_str(&format!(
                "- {} | 来源={} | 找到={} | 请求版本={} | 最新版本={} | 仓库={} | 状态={} | 信息={}\n",
                truncate_chars(&result.package, 120),
                truncate_chars(&result.source, 40),
                result.found,
                truncate_chars(&result.requested_version, 40),
                truncate_chars(&result.latest_version, 40),
                truncate_chars(&result.repository, 200),
                truncate_chars(&result.status, 40),
                truncate_chars(&result.message, 200),
            ));
        }
    }
    user.push_str("\n## 最近日志\n");
    if logs.is_empty() {
        user.push_str("（无日志）\n");
    } else {
        for line in logs.iter().rev().take(AI_MAX_LOGS).rev() {
            user.push_str("- ");
            user.push_str(&truncate_chars(line, 500));
            user.push('\n');
        }
    }
    vec![
        AiMessage {
            role: "system".to_string(),
            content: system.to_string(),
        },
        AiMessage {
            role: "user".to_string(),
            content: truncate_chars(&user, MAX_AI_PROMPT_CHARS),
        },
    ]
}

#[cfg(test)]
mod tests {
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
}
