use regex::Regex;
use std::sync::OnceLock;

/// 函数调用头正则：`函数名(`（函数名允许 R 标识符中的点号，忽略大小写）。
static CALL_HEAD_RE: OnceLock<Regex> = OnceLock::new();

fn call_head_regex() -> &'static Regex {
    CALL_HEAD_RE.get_or_init(|| {
        Regex::new(r"(?i)^\s*([A-Za-z_][A-Za-z0-9_.]*)\s*\(").expect("固定调用头正则必须有效")
    })
}

/// 已知 R 包装函数白名单（忽略大小写）：只有这些函数的调用头会被整体剥离。
/// 不能用字符集逐字符剥离——`install.packages(terra)` 会被剥成 `erra`、
/// 未引号的 `sf` 会被剥坏、`list.files` 会变成 `.files`。
fn is_wrapper_call_name(name: &str) -> bool {
    matches!(
        name.trim().to_ascii_lowercase().as_str(),
        "c" | "list" | "setnames" | "unlist" | "install.packages"
    )
}

/// 循环剥离首部的白名单包装函数调用头（如 `c(`、`list(`），支持嵌套包装；
/// 非白名单函数名或裸包名保持原样。
fn strip_wrapper_call_heads(value: &str) -> &str {
    let mut value = value.trim();
    while let Some(capture) = call_head_regex().captures(value) {
        // 正则整体匹配成功时 group(0) 与 group(1) 必然存在。
        let (Some(name), Some(head)) = (capture.get(1), capture.get(0)) else {
            break;
        };
        if !is_wrapper_call_name(name.as_str()) {
            break;
        }
        value = value[head.end()..].trim_start();
    }
    value
}

pub(crate) fn normalize_managed_package_line(line: &str) -> Option<String> {
    let normalized = line.replace(['，', '、', '；'], ",");
    let call_re = Regex::new(r"(?i)\b(?:install\.packages|BiocManager::install|pacman::p_load|renv::install|pak::pkg_install)\s*\((.*)\)").ok()?;
    let shell = Regex::new(r#"(?i)\b(?:R|Rscript)\s+-e\s+[\"'](.+)[\"']"#).ok()?;
    let body = if let Some(captures) = call_re.captures(&normalized) {
        captures.get(1)?.as_str().to_string()
    } else {
        let captures = shell.captures(&normalized)?;
        return normalize_managed_package_line(captures.get(1)?.as_str());
    };
    let first_argument = first_call_argument(&body);
    let quoted = Regex::new(r#"[\"']([^\"']+)[\"']"#).ok()?;
    let quoted_values = quoted
        .captures_iter(first_argument)
        .filter_map(|capture| {
            capture
                .get(1)
                .map(|value| normalize_package_ref(value.as_str()))
        })
        .collect::<Vec<_>>();
    if !quoted_values.is_empty() {
        return Some(quoted_values.join("\n"));
    }
    Some(
        // 回退分支：仅剥离白名单包装函数的调用头，未引号包名（terra、sf、
        // list.files 等）必须原样保留，再按分隔符拆分。
        strip_wrapper_call_heads(first_argument)
            .trim_end_matches(')')
            .split([',', ';'])
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .collect::<Vec<_>>()
            .join("\n"),
    )
}

fn first_call_argument(body: &str) -> &str {
    let mut quote = None;
    let mut depth = 0usize;
    for (index, character) in body.char_indices() {
        if let Some(active) = quote {
            if character == active {
                quote = None;
            }
            continue;
        }
        match character {
            '\'' | '"' => quote = Some(character),
            '(' | '[' | '{' => depth += 1,
            ')' | ']' | '}' => depth = depth.saturating_sub(1),
            ',' if depth == 0 && following_is_named_argument(&body[index + 1..]) => {
                return &body[..index]
            }
            _ => {}
        }
    }
    body
}

fn following_is_named_argument(value: &str) -> bool {
    let value = value.trim_start();
    let name_len = value
        .chars()
        .take_while(|character| {
            character.is_ascii_alphanumeric() || *character == '_' || *character == '.'
        })
        .count();
    name_len > 0 && value[name_len..].trim_start().starts_with('=')
}

fn normalize_package_ref(value: &str) -> String {
    let Some((package, version)) = value.split_once('@') else {
        return value.to_string();
    };
    if !package.is_empty()
        && package
            .chars()
            .next()
            .is_some_and(|character| character.is_ascii_alphabetic())
        && version
            .chars()
            .next()
            .is_some_and(|character| character.is_ascii_digit())
    {
        format!("{package} {version}")
    } else {
        value.to_string()
    }
}

pub(crate) fn normalize_markdown_table_line(line: &str) -> Option<String> {
    if !line.starts_with('|') || !line.ends_with('|') {
        return None;
    }
    let cells: Vec<String> = line
        .trim_matches('|')
        .split('|')
        .map(|cell| cell.trim().to_string())
        .collect();
    if cells.is_empty() || cells.iter().all(|cell| is_markdown_separator_cell(cell)) {
        return Some(String::new());
    }
    let package = cells.first().map(String::as_str).unwrap_or_default().trim();
    if package.is_empty() || matches!(package, "包名" | "package" | "Package" | "PACKAGE") {
        return Some(String::new());
    }
    let source_hint = cells
        .get(1)
        .map(String::as_str)
        .unwrap_or_default()
        .replace(['（', '）', '(', ')'], " ");
    Some(format!("{package} {source_hint}").trim().to_string())
}

fn is_markdown_separator_cell(cell: &str) -> bool {
    let trimmed = cell.trim();
    !trimmed.is_empty()
        && trimmed
            .chars()
            .all(|character| matches!(character, '-' | ':' | ' '))
        && trimmed.contains('-')
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn 只排除命名参数并保留多个位置参数() {
        assert_eq!(normalize_managed_package_line(
            "install.packages(c(\"dplyr\", \"tidyr\"), repos = \"https://cloud.r-project.org\")"
        ).as_deref(), Some("dplyr\ntidyr"));
        assert_eq!(
            normalize_managed_package_line("pacman::p_load(dplyr, ggplot2)").as_deref(),
            Some("dplyr\nggplot2")
        );
        assert_eq!(
            normalize_managed_package_line("renv::install(\"dplyr@1.1.4\")").as_deref(),
            Some("dplyr 1.1.4")
        );
        assert_eq!(
            normalize_managed_package_line("install.packages(\"@\")").as_deref(),
            Some("@")
        );
    }

    #[test]
    fn 未引号包名不被调用头剥离破坏() {
        // 修复前：字符集逐字符剥离会把 terra 剥成 erra、sf 剥坏、list.files 剥成 .files。
        assert_eq!(
            normalize_managed_package_line("install.packages(terra)").as_deref(),
            Some("terra")
        );
        assert_eq!(
            normalize_managed_package_line("pacman::p_load(sf)").as_deref(),
            Some("sf")
        );
        assert_eq!(
            normalize_managed_package_line("install.packages(list.files)").as_deref(),
            Some("list.files")
        );
        assert_eq!(
            normalize_managed_package_line("BiocManager::install(terra)").as_deref(),
            Some("terra")
        );
        assert_eq!(
            normalize_managed_package_line("install.packages(terra, dependencies = TRUE)")
                .as_deref(),
            Some("terra")
        );
    }

    #[test]
    fn 白名单包装函数调用头仍被剥离() {
        assert_eq!(
            normalize_managed_package_line("install.packages(c(sf, terra))").as_deref(),
            Some("sf\nterra")
        );
        assert_eq!(
            normalize_managed_package_line("install.packages(list(sf, terra))").as_deref(),
            Some("sf\nterra")
        );
        assert_eq!(
            normalize_managed_package_line("renv::install(unlist(list(sf)))").as_deref(),
            Some("sf")
        );
        // list(a="x") 走引号值提取分支，提取出 "x"。
        assert_eq!(
            normalize_managed_package_line("install.packages(list(a=\"x\"))").as_deref(),
            Some("x")
        );
    }

    #[test]
    fn 非白名单函数调用头保持原样不逐字符剥离() {
        // t.test 不在白名单中，调用头必须整体保留（仅去掉配对的尾部括号），
        // 修复前会被字符集剥成 .est(x 之类的残缺文本。
        assert_eq!(
            normalize_managed_package_line("install.packages(t.test(x))").as_deref(),
            Some("t.test(x")
        );
    }
}
