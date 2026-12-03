use crate::logic::*;

/// 单条安装命令的生成参数。
///
/// 参数较多（含仅 GitHub 需要的 `host`），用结构体收拢，避免超长参数列表；
/// `github_host` 为 `None` 时生成的 `install_github` 与历史行为逐字一致。
pub(crate) struct CommandSpec<'a> {
    pub(crate) value: &'a str,
    pub(crate) method: &'a str,
    pub(crate) version: &'a str,
    pub(crate) conditional: bool,
    pub(crate) mirror: &'a str,
    pub(crate) install_dependencies: bool,
    pub(crate) r_lib_path: &'a str,
    /// 私有镜像基地址：仅对 `github` 方法生效，写入 `host = "..."`。
    pub(crate) github_host: Option<&'a str>,
}

#[cfg(test)]
pub(crate) fn generate_command(
    value: &str,
    method: &str,
    version: &str,
    conditional: bool,
    mirror: &str,
    install_dependencies: bool,
) -> Result<String, String> {
    generate_command_with_lib(
        value,
        method,
        version,
        conditional,
        mirror,
        install_dependencies,
        "",
    )
}

pub(crate) fn generate_command_with_lib(
    value: &str,
    method: &str,
    version: &str,
    conditional: bool,
    mirror: &str,
    install_dependencies: bool,
    r_lib_path: &str,
) -> Result<String, String> {
    generate_command_from_spec(&CommandSpec {
        value,
        method,
        version,
        conditional,
        mirror,
        install_dependencies,
        r_lib_path,
        github_host: None,
    })
}

pub(crate) fn generate_command_from_spec(spec: &CommandSpec<'_>) -> Result<String, String> {
    let value = spec.value;
    let method = spec.method;
    let version = spec.version;
    let conditional = spec.conditional;
    let mirror = spec.mirror;
    let install_dependencies = spec.install_dependencies;
    let r_lib_path = spec.r_lib_path;
    let github_host = spec.github_host;
    let dependencies = if install_dependencies {
        "TRUE"
    } else {
        "FALSE"
    };
    let local_value = local_package_name(value);
    let escaped_value = escape_r(&local_value);
    let escaped_mirror = escape_r(mirror);
    let lib_arg = if r_lib_path.is_empty() {
        String::new()
    } else {
        format!(", lib = \"{}\"", escape_r(r_lib_path))
    };
    let mut package_name = local_package_name(&extract_package_name(value));
    let mut effective_version = version.to_string();

    let raw = match method {
        "devtools" => {
            let url = normalize_install_archive_url(value)?;
            format!("devtools::install_url(\"{}\", dependencies = {dependencies}{lib_arg})", escape_r(&url), lib_arg = lib_arg)
        }
        "remotes" => {
            let url = normalize_install_archive_url(value)?;
            format!("remotes::install_url(\"{}\", dependencies = {dependencies}{lib_arg})", escape_r(&url), lib_arg = lib_arg)
        }
        "github" => {
            let Some(repository) = normalize_github_repository(value) else {
                return Err(format!("{value} 不是有效的 GitHub 仓库标识，应为 owner/repo"));
            };
            package_name = github_repo_name(&repository).unwrap_or_else(|| repository.clone());
            let host_arg = match github_host {
                Some(host) if !host.is_empty() => format!("host = \"{}\", ", escape_r(host)),
                _ => String::new(),
            };

            format!("remotes::install_github(\"{}\", {host_arg}upgrade = \"never\", dependencies = {dependencies}{lib_arg})", escape_r(&repository), lib_arg = lib_arg)
        }
        "base" => format!("install.packages(\"{escaped_value}\", repos = \"{escaped_mirror}\", dependencies = {dependencies}{lib_arg})"),
        "version" => return Ok(format!("packageVersion(\"{escaped_value}\")")),
        "remotesVersion" => {
            if version.is_empty() {
                return Err(format!("{value} 缺少可用于 install_version 的版本号"));
            }
            if !is_clean_version(version) {
                return Err(format!("{value} 的版本号格式不适合 install_version: {version}"));
            }
            format!(
                "remotes::install_version(\"{escaped_value}\", version = \"{}\", repos = \"{escaped_mirror}\", upgrade = \"never\", dependencies = {dependencies}{lib_arg})",
                escape_r(version),
                lib_arg = lib_arg
            )
        }
        "biocManager" => format!("BiocManager::install(\"{escaped_value}\", update = FALSE, ask = FALSE, dependencies = {dependencies}{lib_arg})"),
        "rForge" => format!("install.packages(\"{escaped_value}\", repos = \"https://R-Forge.R-project.org\", type = \"source\", dependencies = {dependencies}{lib_arg})"),
        "biocGit" => {
            let (real_version, bioc_version) = version.split_once('|').unwrap_or((version, "3.18"));
            if !is_valid_package_name(value) || value.contains('/') {
                return Err(format!("{value} 不是有效的 Bioconductor 包名"));
            }
            if !is_valid_bioc_version(bioc_version) {
                return Err(format!("Bioconductor 版本格式无效: {bioc_version}"));
            }
            effective_version = real_version.to_string();
            let release = format!("RELEASE_{}", bioc_version.replace('.', "_"));
            format!(
                "remotes::install_git(\"https://git.bioconductor.org/packages/{escaped_value}\", ref = \"{release}\", upgrade = \"never\", dependencies = {dependencies}{lib_arg})"
            )
        }
        "auto" => format!("install.packages(\"{escaped_value}\", repos = \"{escaped_mirror}\", dependencies = {dependencies}{lib_arg})"),
        // 兜底：`privateMirror` 的路由在 script_generation 中已展开为具体方法，
        // 若仍有残留则按 CRAN 仓库语义处理，镜像已由调用方改写为 `{base}/cran`。
        "privateMirror" => format!("install.packages(\"{escaped_value}\", repos = \"{escaped_mirror}\", dependencies = {dependencies}{lib_arg})"),
        _ => return Err(format!("不支持的安装方式: {method}")),
    };

    if !conditional || package_name.is_empty() {
        return Ok(raw);
    }

    let version_check = if !effective_version.is_empty() && method != "biocManager" {
        format!(
            " || packageVersion(\"{}\") != \"{}\"",
            escape_r(&package_name),
            escape_r(&effective_version)
        )
    } else {
        String::new()
    };
    let display_version = if effective_version.is_empty() {
        String::new()
    } else {
        format!(" ({})", escape_r(&effective_version))
    };
    Ok(format!(
        "if (!requireNamespace(\"{}\", quietly = TRUE){version_check}) {{\r\n  {raw}\r\n}} else {{\r\n  message(\"{}{display_version} 已存在，跳过安装。\")\r\n}}",
        escape_r(&package_name),
        escape_r(&package_name)
    ))
}
