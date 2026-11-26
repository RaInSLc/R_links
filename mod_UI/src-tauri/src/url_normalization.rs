use crate::models::MAX_FIELD_CHARS;
use url::Url;

/// 私有镜像基地址默认值。
///
/// 私有镜像按项目既定形态使用 HTTP（内网自建，通常不配置 TLS），
/// 因此不能复用强制 HTTPS 的 `normalize_cran_mirror_url`。
pub const DEFAULT_PRIVATE_MIRROR_BASE: &str = "http://iyun70.com:18011/softs/Rpackages";

pub fn normalize_http_url(value: &str, field_name: &str) -> Result<String, String> {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        return Err(format!("{field_name}不能为空"));
    }
    if trimmed.len() > MAX_FIELD_CHARS || trimmed.chars().any(|character| character.is_control()) {
        return Err(format!("{field_name}包含非法字符或长度过长"));
    }
    let parsed = Url::parse(trimmed).map_err(|_| format!("{field_name}必须是有效 URL"))?;
    match parsed.scheme() {
        "http" | "https" => {}
        _ => return Err(format!("{field_name}仅支持 http 或 https")),
    }
    if parsed.host_str().is_none() {
        return Err(format!("{field_name}缺少主机名"));
    }
    if parsed.port().is_some() || url_has_explicit_port(trimmed) {
        return Err(format!("{field_name}不允许包含显式端口"));
    }
    if !parsed.username().is_empty() || parsed.password().is_some() {
        return Err(format!("{field_name}不允许包含用户名或密码"));
    }
    Ok(parsed.to_string())
}

pub fn normalize_https_url(value: &str, field_name: &str) -> Result<String, String> {
    let normalized = normalize_http_url(value, field_name)?;
    if Url::parse(&normalized)
        .map_err(|_| format!("{field_name}必须是有效 URL"))?
        .scheme()
        != "https"
    {
        return Err(format!("{field_name}仅支持 https"));
    }
    Ok(normalized)
}

pub fn normalize_cran_mirror_url(value: &str) -> Result<String, String> {
    let normalized = normalize_https_url(value, "CRAN 镜像")?;
    let parsed = Url::parse(&normalized).map_err(|_| "CRAN 镜像必须是有效 URL".to_string())?;
    if parsed.query().is_some() || parsed.fragment().is_some() {
        return Err("CRAN 镜像不允许包含查询参数或片段".to_string());
    }
    Ok(format!("{}/", normalized.trim_end_matches('/')))
}

/// 校验并归一化私有镜像基地址。
///
/// 与 [`normalize_cran_mirror_url`] 的用途不同：私有镜像允许 HTTP，也允许显式端口
/// （例如 `http://iyun70.com:18011/softs/Rpackages`），但必须是可解析的“纯基地址”：
/// 不允许用户名/密码、查询参数和片段；末尾多余的斜杠会被归一化掉，
/// 以便安全拼接 `/cran`、`/bioconductor` 等子路径。
///
/// 传入空字符串时回退到 [`DEFAULT_PRIVATE_MIRROR_BASE`]，与界面「留空时使用默认地址」
/// 的文案保持一致。
pub fn normalize_private_mirror_base(value: &str) -> Result<String, String> {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        return Ok(DEFAULT_PRIVATE_MIRROR_BASE.to_string());
    }
    if trimmed.len() > MAX_FIELD_CHARS || trimmed.chars().any(|character| character.is_control()) {
        return Err("私有镜像地址包含非法字符或长度过长".to_string());
    }
    let parsed = Url::parse(trimmed).map_err(|_| "私有镜像地址必须是有效 URL".to_string())?;
    match parsed.scheme() {
        "http" | "https" => {}
        _ => return Err("私有镜像地址仅支持 http 或 https".to_string()),
    }
    if parsed.host_str().unwrap_or_default().is_empty() {
        return Err("私有镜像地址缺少主机名".to_string());
    }
    if !parsed.username().is_empty() || parsed.password().is_some() {
        return Err("私有镜像地址不允许包含用户名或密码".to_string());
    }
    if parsed.query().is_some() || parsed.fragment().is_some() {
        return Err("私有镜像地址不允许包含查询参数或片段".to_string());
    }
    let base = parsed.as_str().trim_end_matches('/').to_string();
    if base.is_empty() {
        return Err("私有镜像地址必须是有效 URL".to_string());
    }
    Ok(base)
}

pub fn url_has_explicit_port(value: &str) -> bool {
    let trimmed = value.trim();
    let Some(scheme_end) = trimmed.find("://") else {
        return false;
    };
    let authority_start = scheme_end + 3;
    let authority_end = trimmed[authority_start..]
        .find(['/', '?', '#'])
        .map(|index| authority_start + index)
        .unwrap_or(trimmed.len());
    let authority = &trimmed[authority_start..authority_end];
    let host_port = authority
        .rsplit_once('@')
        .map(|(_, host_port)| host_port)
        .unwrap_or(authority);
    if let Some(rest) = host_port.strip_prefix('[') {
        return rest
            .find(']')
            .is_some_and(|index| rest[index + 1..].starts_with(':'));
    }
    host_port.contains(':')
}
