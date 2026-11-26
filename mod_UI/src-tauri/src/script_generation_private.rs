//! 「私有镜像」安装策略的地址拼装与脚本头部生成。
//!
//! 私有镜像把 CRAN、Bioconductor 与 GitHub 三类上游统一代理到同一个基地址
//! （见 home_download README 第四节）：
//!
//! - CRAN：`{base}/cran`
//! - Bioconductor：`{base}/bioconductor`，其版本映射文件为 `{base}/bioconductor/config.yaml`
//! - GitHub：`remotes::install_github(..., host = "{base}")`，host 必须是基地址本身，
//!   不能带 `/github-api` 后缀（该路径只做 REST 代理，tarball 会跳转到外网）。
//!
//! 本模块只负责“怎么拼地址、头部写什么”，路由决策仍在 `script_generation`。
use crate::logic::*;
use crate::models::normalize_private_mirror_base;
use url::Url;

/// 解析私有镜像基地址；空值回退默认地址，非法值直接报错。
pub(crate) fn resolve_private_mirror_base(value: &str) -> Result<String, String> {
    normalize_private_mirror_base(value)
}

/// CRAN 仓库地址：`{base}/cran`。
pub(crate) fn private_cran_repo(base: &str) -> String {
    format!("{base}/cran")
}

/// Bioconductor 仓库地址：`{base}/bioconductor`。
pub(crate) fn private_bioc_repo(base: &str) -> String {
    format!("{base}/bioconductor")
}

/// Bioconductor 版本映射文件：`{base}/bioconductor/config.yaml`。
///
/// BiocManager 通过 `BIOCONDUCTOR_CONFIG_FILE` 读取它，remotes 通过
/// `R_BIOC_CONFIG_URL` 读取它；两个变量互不相通，都必须设置。
pub(crate) fn private_bioc_config(base: &str) -> String {
    format!("{}/config.yaml", private_bioc_repo(base))
}

/// 把 CRAN 归档包的公网 URL 映射到私有镜像下的同一路径。
///
/// 私有镜像按 `{base}/cran/<原 path>` 回源缓存（`/src/contrib/Archive/...` 原样保留），
/// 所以只替换 scheme 与 host，不重排、不裁剪路径。
///
/// 只有路径里含 `/src/contrib/` 时才认为是 CRAN 仓库文件并返回 `Some`；
/// 其余地址（例如用户自建文件服务、非 CRAN 的 tarball）返回 `None`，
/// 由调用方决定是走镜像的 Archive 索引还是保留原始地址并显式提示。
///
/// 带查询参数或片段的地址一律返回 `None`：改写会丢掉 `?token=…` 这类签名语义，
/// 保留原址交给 `normalize_install_archive_url` 明确报错，比静默改写更安全。
pub(crate) fn private_archive_url(base: &str, archive_url: &str) -> Option<String> {
    let parsed = Url::parse(archive_url.trim()).ok()?;
    if parsed.query().is_some() || parsed.fragment().is_some() {
        return None;
    }
    let path = parsed.path();
    let index = path.find("/src/contrib/")?;
    Some(format!("{}{}", private_cran_repo(base), &path[index..]))
}

/// 私有镜像下的归档地址改写：能映射到 `{base}/cran/...` 就改写并说明注释，
/// 否则显式提示并保留原值（不允许静默放过公网地址）。
///
/// 返回 `true` 表示 `value` 已被改写为镜像路径。
pub(crate) fn rewrite_archive_for_private_mirror(
    base: &str,
    value: &mut String,
    output: &mut Vec<String>,
) -> bool {
    match private_archive_url(base, value) {
        Some(rewritten) => {
            output.push("# [归档文件经私有镜像回源]".to_string());
            *value = rewritten;
            true
        }
        None => {
            output.push("# [提示: 该归档地址无法映射到私有镜像，已保留原始地址]".to_string());
            false
        }
    }
}

/// 检索结果命中的 CRAN 归档包在私有镜像策略下的路由决策。
///
/// 1. 归档 URL 能映射到 `{base}/cran/...` → `remotes::install_url(<镜像路径>)`；
/// 2. 映射不了但有干净版本号 → `remotes::install_version(repos = "{base}/cran")`，
///    从镜像的 Archive 索引取；
/// 3. 都不行 → 保留原始公网 URL，并在脚本里显式提示（不静默）。
///
/// 未选私有镜像时保持既有口径：直连公网归档地址。
pub(crate) fn route_private_archive(
    private_mirror: Option<&str>,
    repository: &str,
    latest_version: &str,
    method: &mut String,
    value: &mut String,
    version: &mut String,
    output: &mut Vec<String>,
) {
    if let Some(base) = private_mirror {
        if let Some(rewritten) = private_archive_url(base, repository) {
            output.push("# [归档文件经私有镜像回源]".to_string());
            *method = "remotes".to_string();
            *value = rewritten;
            version.clear();
            return;
        }
        // 映射不了（非 CRAN 路径，或带 query/fragment 不能安全改写）：
        // 有干净版本号就改走镜像的 Archive 索引，避免把 token 之类静默丢掉。
        output.push("# [提示: 该归档地址无法映射到私有镜像]".to_string());
        if is_clean_version(latest_version) {
            *method = "remotesVersion".to_string();
            *version = latest_version.to_string();
            return;
        }
    }
    *method = "remotes".to_string();
    *value = repository.to_string();
    version.clear();
}

/// 生成脚本头部的私有镜像统一配置。
///
/// 返回的每一行都是独立的 R 语句/注释，由调用方按 `\r\n` 拼接进脚本，
/// 保证在生成任何安装命令之前完成仓库与环境变量设置。
pub(crate) fn private_mirror_header(base: &str) -> Vec<String> {
    let cran = escape_r(&private_cran_repo(base));
    let bioc = escape_r(&private_bioc_repo(base));
    let config = escape_r(&private_bioc_config(base));
    vec![
        format!(
            "# [私有镜像: {} | CRAN/Bioconductor/GitHub 统一走私有镜像]",
            escape_r(base)
        ),
        format!("options(repos = c(CRAN = \"{cran}\"), BioC_mirror = \"{bioc}\", timeout = 1800)"),
        format!("Sys.setenv(BIOCONDUCTOR_CONFIG_FILE = \"{config}\")"),
        format!("Sys.setenv(R_BIOC_CONFIG_URL = \"{config}\")"),
    ]
}

/// 私有镜像未代理的上游提示。
///
/// R-Forge 与 `git.bioconductor.org` 都不在私有镜像的代理范围内：前者上游不可达，
/// 后者只代理 tarball 与 REST 路径。生成脚本时显式标注，避免把“统一走私有镜像”
/// 误读成这两个来源也可离线安装。
pub(crate) fn private_mirror_gap_comment(method: &str) -> Option<String> {
    match method {
        "rForge" => Some("# [提示: R-Forge 未纳入私有镜像，仍直连 R-Forge.R-project.org，需要外网可达]".to_string()),
        "biocGit" => Some("# [提示: Bioconductor 历史版本走 git.bioconductor.org，私有镜像只代理 tarball 与 REST]".to_string()),
        _ => None,
    }
}
