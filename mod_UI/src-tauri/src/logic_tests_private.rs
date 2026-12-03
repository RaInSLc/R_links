//! 「私有镜像」安装策略的回归测试。
//!
//! 覆盖四类风险：
//! 1. 路由与智能路由一致（cran/bioc/github/归档 URL/指定版本）；
//! 2. 脚本头部只 source 一次 `setup.R` 接管 CRAN/Bioconductor/GitHub，不再内联冗长配置；
//! 3. 生成的私有镜像脚本能被历史记录解析（脚本自身校验闭环，含子目录 GitHub 包）；
//! 4. 未选择私有镜像时既有输出不回归。
#[cfg(test)]
#[allow(unused_imports)]
mod tests {
    use crate::logic::*;
    use crate::models::{
        normalize_private_mirror_base, GenerateOptions, InputRules, PackageInput, SearchResult,
        DEFAULT_PRIVATE_MIRROR_BASE,
    };

    const PRIVATE_BASE: &str = "http://iyun70.com:18011/softs/Rpackages";

    fn private_options(private_mirror: &str) -> GenerateOptions {
        GenerateOptions {
            method: "privateMirror".to_string(),
            conditional: false,
            install_dependencies: true,
            mirror: "https://cloud.r-project.org".to_string(),
            private_mirror: private_mirror.to_string(),
            ..Default::default()
        }
    }

    fn result(package: &str, source: &str, repository: &str, version: &str) -> SearchResult {
        SearchResult {
            package: package.to_string(),
            requested_version: String::new(),
            latest_version: version.to_string(),
            repository: repository.to_string(),
            real_name: package.to_string(),
            source: source.to_string(),
            found: true,
            message: "验证成功".to_string(),
            status: "found".to_string(),
            stage: "final".to_string(),
        }
    }

    /// 私有镜像脚本里不能出现任何公网主机（CRAN / Bioconductor / GitHub API）。
    fn assert_public_hosts_absent(script: &str) {
        for host in [
            "cran.r-project.org",
            "cloud.r-project.org",
            "bioconductor.org",
            "api.github.com",
        ] {
            assert!(
                !script.contains(host),
                "私有镜像脚本不应包含公网主机 {host}，实际脚本：{script}"
            );
        }
    }

    #[test]
    fn private_mirror_header_sources_setup_r() {
        let script = generate_script(
            "dplyr",
            &private_options(PRIVATE_BASE),
            &[result("dplyr", "cran", "", "1.1.4")],
        )
        .expect("私有镜像应可生成脚本");

        assert!(script.contains("# [私有镜像: "), "缺少私有镜像说明注释");
        assert!(
            script.contains(&format!("source(\"{PRIVATE_BASE}/setup.R\")")),
            "缺少 setup.R 统一接管，实际脚本：{script}"
        );
        // 冗长的内联配置已收敛进 setup.R，不应再出现在生成的脚本里。
        assert!(!script.contains("BioC_mirror"));
        assert!(!script.contains("BIOCONDUCTOR_CONFIG_FILE"));
        assert!(!script.contains("R_BIOC_CONFIG_URL"));
        // setup.R 必须出现在第一条安装命令之前。
        let header = script.find("setup.R").expect("头部必须存在");
        let install = script
            .find("remotes::install_version(")
            .expect("必须生成安装命令");
        assert!(header < install);
    }

    #[test]
    fn private_mirror_cran_result_uses_mirror_cran_for_pinned_version() {
        let script = generate_script(
            "dplyr",
            &private_options(PRIVATE_BASE),
            &[result("dplyr", "cran", "", "1.1.4")],
        )
        .expect("生成脚本成功");

        // 智能路由拿到 CRAN 版本号时走 install_version，私有镜像只需替换 repos。
        assert!(script.contains(&format!("remotes::install_version(\"dplyr\", version = \"1.1.4\", repos = \"{PRIVATE_BASE}/cran\"")));
        assert!(!script.contains("cloud.r-project.org"));
    }

    #[test]
    fn private_mirror_binary_result_uses_mirror_cran_for_install_packages() {
        let script = generate_script(
            "dplyr",
            &private_options(PRIVATE_BASE),
            &[result("dplyr", "cran-binary", "", "1.1.4")],
        )
        .expect("生成脚本成功");

        assert!(script.contains(&format!(
            "install.packages(\"dplyr\", repos = \"{PRIVATE_BASE}/cran\", dependencies = TRUE)"
        )));
        assert!(!script.contains("cloud.r-project.org"));
    }

    #[test]
    fn private_mirror_bioc_install_uses_mirror_repository() {
        let script = generate_script(
            "celldex",
            &private_options(PRIVATE_BASE),
            &[result("celldex", "bioc", "", "1.12.0")],
        )
        .expect("生成脚本成功");

        assert!(script.contains("BiocManager::install(\"celldex\""));
        assert!(script.contains(&format!("source(\"{PRIVATE_BASE}/setup.R\")")));
    }

    #[test]
    fn private_mirror_github_relies_on_setup_r_without_host() {
        let script = generate_script(
            "presto",
            &private_options(PRIVATE_BASE),
            &[result("presto", "github", "immunogenomics/presto", "1.0.0")],
        )
        .expect("生成脚本成功");

        assert!(script.contains(
            "remotes::install_github(\"immunogenomics/presto\", upgrade = \"never\", dependencies = TRUE)"
        ));
        // GitHub 路由已由 setup.R 接管，不再传 host；也不能出现 /github-api 后缀。
        assert!(!script.contains("host = "));
        assert!(!script.contains("Rpackages/github-api"));
        assert!(script.contains(&format!("source(\"{PRIVATE_BASE}/setup.R\")")));
    }

    #[test]
    fn private_mirror_subdir_github_uses_repo_name_not_subdir() {
        let mut options = private_options(PRIVATE_BASE);
        options.conditional = true;
        let script = generate_script("bnprks/BPCells/r", &options, &[])
            .expect("子目录 GitHub 包应可生成脚本");

        assert!(
            script.contains("remotes::install_github(\"bnprks/BPCells/r\", upgrade = \"never\""),
            "应保留 owner/repo/subdir 形式，实际脚本：{script}"
        );
        // 子目录 `r` 不是包名，条件判断必须用仓库名 `BPCells`。
        assert!(script.contains("requireNamespace(\"BPCells\", quietly = TRUE)"));
        assert!(!script.contains("requireNamespace(\"r\", quietly = TRUE)"));

        let records = build_history_records(&script);
        assert_eq!(records.len(), 1, "子目录 install_github 必须被历史解析识别");
        assert_eq!(records[0].package_name, "BPCells");
        assert_eq!(records[0].tool_name, "GitHub");
    }

    #[test]
    fn private_mirror_pinned_version_uses_mirror_cran() {
        let script = generate_script(
            "igraph 1.2.11",
            &private_options(PRIVATE_BASE),
            &[result("igraph", "cran", "", "2.0.0")],
        )
        .expect("生成脚本成功");

        assert!(script.contains("remotes::install_version(\"igraph\", version = \"1.2.11\""));
        assert!(script.contains(&format!("repos = \"{PRIVATE_BASE}/cran\"")));
    }

    /// 显式输入的 CRAN 归档 URL 同样必须改写到私有镜像，且脚本里不能残留任何公网主机。
    #[test]
    fn private_mirror_explicit_archive_url_is_rewritten() {
        let url = "https://cran.r-project.org/src/contrib/Archive/fastshap/fastshap_0.1.1.tar.gz";
        let script = generate_script(url, &private_options(PRIVATE_BASE), &[])
            .expect("私有镜像应允许归档 URL 输入");

        assert!(
            script.contains(&format!(
                "remotes::install_url(\"{PRIVATE_BASE}/cran/src/contrib/Archive/fastshap/fastshap_0.1.1.tar.gz\""
            )),
            "显式归档 URL 必须改写到私有镜像，实际脚本：{script}"
        );
        assert!(script.contains("# [归档文件经私有镜像回源]"));
        assert_public_hosts_absent(&script);
    }

    /// 非 CRAN 的归档地址无法映射到私有镜像：保留原值，但必须显式提示，不能静默。
    #[test]
    fn private_mirror_unmappable_archive_url_is_reported() {
        let url = "https://files.example.com/tarballs/fastshap_0.1.1.tar.gz";
        let script = generate_script(url, &private_options(PRIVATE_BASE), &[])
            .expect("私有镜像应允许任意归档 URL 输入");

        assert!(script.contains(&format!("remotes::install_url(\"{url}\"")));
        assert!(script.contains("# [提示: 该归档地址无法映射到私有镜像，已保留原始地址]"));
    }

    /// 带查询参数的归档地址不能被静默改写：丢掉 `?token=…` 会改掉签名语义。
    ///
    /// 显式输入在输入解析阶段就被拒（`第 N 行 URL 输入格式无效`），既不生成脚本，
    /// 也不会退回 `install_version` 把 token 语义悄悄丢掉；错误里不回显敏感查询串。
    #[test]
    fn private_mirror_queried_archive_input_is_rejected() {
        let url = "https://cran.r-project.org/src/contrib/Archive/x/x_1.0.tar.gz?token=abc";
        let error = generate_script(url, &private_options(PRIVATE_BASE), &[])
            .expect_err("带查询参数的归档地址必须报错而不是静默改写");

        assert!(error.contains("URL 输入格式无效"), "实际错误：{error}");
        assert!(
            !error.contains("token"),
            "错误信息不应回显敏感查询串：{error}"
        );
    }

    /// 纯函数口径：只有「无 query/fragment 的 CRAN 仓库路径」才允许映射到私有镜像。
    ///
    /// 带 `?token=…` / `#frag` 的地址返回 `None`，避免改写时把签名语义静默丢掉；
    /// 非 CRAN 路径（例如自建文件服务）同样返回 `None`。
    #[test]
    fn private_archive_url_refuses_query_fragment_and_non_cran_paths() {
        let archive = "https://cran.r-project.org/src/contrib/Archive/x/x_1.0.tar.gz";
        assert_eq!(
            private_archive_url(PRIVATE_BASE, archive),
            Some(format!(
                "{PRIVATE_BASE}/cran/src/contrib/Archive/x/x_1.0.tar.gz"
            ))
        );
        assert_eq!(
            private_archive_url(PRIVATE_BASE, &format!("{archive}?token=abc")),
            None
        );
        assert_eq!(
            private_archive_url(PRIVATE_BASE, &format!("{archive}#frag")),
            None
        );
        assert_eq!(
            private_archive_url(
                PRIVATE_BASE,
                "https://files.example.com/tarballs/x_1.0.tar.gz"
            ),
            None
        );
    }

    /// 检索结果命中的 CRAN 归档包（`repository` 是完整公网 Archive URL）必须改写到私有镜像：
    /// 这是「版本锁定命中已下架版本」的真实链路（search_cran 生成完整 URL 写入 repository）。
    #[test]
    fn private_mirror_cran_archive_result_rewrites_host_keeps_path() {
        let archive =
            "https://cran.r-project.org/src/contrib/Archive/oncoPredict/oncoPredict_0.2.0.tar.gz";
        let script = generate_script(
            "oncoPredict",
            &private_options(PRIVATE_BASE),
            &[result("oncoPredict", "cran", archive, "0.2.0")],
        )
        .expect("归档包应可生成脚本");

        assert!(
            script.contains(&format!(
                "remotes::install_url(\"{PRIVATE_BASE}/cran/src/contrib/Archive/oncoPredict/oncoPredict_0.2.0.tar.gz\", dependencies = TRUE)"
            )),
            "归档 URL 必须改写为私有镜像路径，实际脚本：{script}"
        );
        assert!(script.contains("# [归档文件经私有镜像回源]"));
        assert_public_hosts_absent(&script);
        // 改写后的归档命令仍必须被历史解析识别，否则历史记录会静默丢失。
        let records = build_history_records(&script);
        assert_eq!(records.len(), 1, "改写后的 install_url 必须被历史解析识别");
        assert!(records[0]
            .command
            .contains(&format!("{PRIVATE_BASE}/cran/src/contrib/Archive/")));
    }

    /// 旧口径的 `repository == "archive"`（只有标记、没有完整 URL）不会进入 URL 改写分支，
    /// 而是走通用 `remotesVersion`：只要检索结果里有干净版本号，就从镜像的 CRAN 仓库按
    /// 版本安装，不会直连公网 tarball。
    ///
    /// 注：本用例走**检索结果**路径，`rewritten == false` 的“保留原址并提示”分支不可达：
    /// 进入该分支要求 `is_cran_archive_result` 为真（只可能是 `archive` 标记或官方 Archive
    /// URL 前缀），后者必含 `/src/contrib/`，`private_archive_url` 必返回 `Some`；提示
    /// 行为由显式输入路径覆盖（`private_mirror_unmappable_archive_url_is_reported`）。
    #[test]
    fn private_mirror_unmappable_archive_result_falls_back_to_install_version() {
        let script = generate_script(
            "oncoPredict",
            &private_options(PRIVATE_BASE),
            &[result("oncoPredict", "cran", "archive", "0.2.0")],
        )
        .expect("归档包应可生成脚本");

        assert!(script.contains(&format!(
            "remotes::install_version(\"oncoPredict\", version = \"0.2.0\", repos = \"{PRIVATE_BASE}/cran\""
        )));
        assert!(!script.contains("cran.r-project.org"));
        // 没有 URL 的输入不应凭空出现“保留原始地址”提示。
        assert!(!script.contains("已保留原始地址"));
    }

    /// 私有镜像不使用 `options.mirror`，因此不能因为该字段是非 HTTPS 地址而阻断生成；
    /// 非私有镜像策略仍然强制 HTTPS，行为不变。
    #[test]
    fn private_mirror_skips_unused_cran_mirror_validation() {
        let mut options = private_options(PRIVATE_BASE);
        options.mirror = "ftp://invalid".to_string();
        let script = generate_script("dplyr", &options, &[result("dplyr", "cran", "", "1.1.4")])
            .expect("私有镜像不应校验未使用的 CRAN 镜像");
        assert!(script.contains(&format!("repos = \"{PRIVATE_BASE}/cran\"")));

        let mut auto_options = options.clone();
        auto_options.method = "auto".to_string();
        assert!(
            generate_script(
                "dplyr",
                &auto_options,
                &[result("dplyr", "cran", "", "1.1.4")]
            )
            .is_err(),
            "非私有镜像策略仍应强制 HTTPS 镜像"
        );
    }

    #[test]
    fn private_mirror_empty_option_falls_back_to_default_base() {
        let script = generate_script(
            "dplyr",
            &private_options("   "),
            &[result("dplyr", "cran-binary", "", "1.1.4")],
        )
        .expect("空地址应回退默认值");

        assert!(script.contains(&format!(
            "install.packages(\"dplyr\", repos = \"{DEFAULT_PRIVATE_MIRROR_BASE}/cran\""
        )));
        assert_eq!(
            normalize_private_mirror_base("").unwrap(),
            DEFAULT_PRIVATE_MIRROR_BASE
        );
    }

    #[test]
    fn private_mirror_rejects_unsafe_base_address() {
        for base in [
            "http://user:pass@iyun70.com/softs/Rpackages",
            "http://iyun70.com/softs/Rpackages?token=secret",
            "http://iyun70.com/softs/Rpackages#cran",
            "ftp://iyun70.com/softs/Rpackages",
        ] {
            assert!(
                generate_script(
                    "dplyr",
                    &private_options(base),
                    &[result("dplyr", "cran", "", "1.1.4")],
                )
                .is_err(),
                "{base} 不应被接受"
            );
        }
    }

    #[test]
    fn generated_private_mirror_script_passes_its_own_history_validation() {
        // 同一套安装命令口径在生成侧与历史解析侧各有一份，必须互相闭环：
        // 私有镜像脚本里的命令若不能被识别，历史记录会静默丢失。
        let script = generate_script(
            "dplyr",
            &private_options(PRIVATE_BASE),
            &[result("dplyr", "cran", "", "1.1.4")],
        )
        .expect("生成脚本成功");

        let records = build_history_records(&script);
        assert_eq!(
            records.len(),
            1,
            "私有镜像的 install.packages 必须被历史解析识别"
        );
        assert_eq!(records[0].package_name, "dplyr");
        assert!(records[0].command.contains(&format!("{PRIVATE_BASE}/cran")));
        assert!(supported_private_mirror_repo(&format!(
            "{PRIVATE_BASE}/cran"
        )));
        assert!(supported_private_mirror_repo(&format!(
            "{PRIVATE_BASE}/bioconductor"
        )));
        // 任意 HTTP 地址不能被顺手放行。
        assert!(!supported_private_mirror_repo("http://example.com"));
        assert!(!supported_private_mirror_repo("/cran"));
    }

    #[test]
    fn generated_private_mirror_github_command_passes_history_validation() {
        let script = generate_script(
            "presto",
            &private_options(PRIVATE_BASE),
            &[result("presto", "github", "immunogenomics/presto", "1.0.0")],
        )
        .expect("生成脚本成功");

        let records = build_history_records(&script);
        assert_eq!(
            records.len(),
            1,
            "setup.R 模式下的 install_github 必须被历史解析识别"
        );
        assert_eq!(records[0].tool_name, "GitHub");
        assert_eq!(records[0].package_name, "presto");
        assert!(!records[0].command.contains("host = "));
        // 旧脚本里的带 host 命令仍应被历史解析兼容（向后兼容，不再生成）。
        assert!(supported_private_github_history_command(&format!("remotes::install_github(\"owner/repo\", host = \"{PRIVATE_BASE}\", upgrade = \"never\", dependencies = TRUE)")));
        // host 带 /github-api 或凭据时必须拒绝。
        assert!(!supported_private_github_history_command(&format!(
            "remotes::install_github(\"owner/repo\", host = \"{PRIVATE_BASE}/github-api\", upgrade = \"never\", dependencies = TRUE)"
        )));
        assert!(!supported_private_github_history_command("remotes::install_github(\"owner/repo\", host = \"http://user:pass@x/y\", upgrade = \"never\", dependencies = TRUE)"));
    }

    #[test]
    fn non_private_methods_keep_existing_output() {
        // mirror 留空时后端使用固定默认值（不带末尾斜杠），与既定基础命令逐字一致。
        let options = GenerateOptions {
            method: "base".to_string(),
            conditional: false,
            install_dependencies: true,
            ..Default::default()
        };
        let script = generate_script("dplyr", &options, &[]).expect("生成脚本成功");

        assert!(!script.contains("私有镜像"));
        assert!(!script.contains("host = "));
        assert!(script.contains("install.packages(\"dplyr\", repos = \"https://cloud.r-project.org\", dependencies = TRUE)"));
    }

    #[test]
    fn private_mirror_gap_comment_marks_unmirrored_sources() {
        assert!(private_mirror_gap_comment("rForge").is_some());
        assert!(private_mirror_gap_comment("biocGit").is_some());
        assert!(private_mirror_gap_comment("base").is_none());
        assert!(private_mirror_gap_comment("github").is_none());
    }

    /// 私有镜像下即使配置了 RSPM 二进制镜像，也不能输出 win.binary/mac.binary 头部。
    #[test]
    fn private_mirror_suppresses_rspm_binary_header() {
        let mut options = private_options(PRIVATE_BASE);
        options.mirror = "https://packagemanager.posit.co/cran/latest".to_string();
        let script = generate_script("dplyr", &options, &[result("dplyr", "cran", "", "1.1.4")])
            .expect("私有镜像应忽略 RSPM 二进制镜像头");

        assert!(!script.contains("win.binary"));
        assert!(!script.contains("RSPM 二进制镜像"));
        assert!(script.contains(&format!("repos = \"{PRIVATE_BASE}/cran\"")));
    }

    /// 混合来源（当前版本 CRAN + 归档 CRAN + BioC + GitHub）必须全部落在私有镜像上，
    /// 且脚本里不能出现任何公网主机。
    #[test]
    fn private_mirror_mixed_sources_all_route_to_mirror() {
        let archive =
            "https://cran.r-project.org/src/contrib/Archive/oncoPredict/oncoPredict_0.2.0.tar.gz";
        let results = vec![
            result("dplyr", "cran", "", "1.1.4"),
            result("celldex", "bioc", "", "1.12.0"),
            result("presto", "github", "immunogenomics/presto", "1.0.0"),
            result("oncoPredict", "cran", archive, "0.2.0"),
        ];
        let script = generate_script(
            "dplyr\ncelldex\npresto\noncoPredict",
            &private_options(PRIVATE_BASE),
            &results,
        )
        .expect("混合来源应可生成脚本");

        assert!(script.contains(&format!("source(\"{PRIVATE_BASE}/setup.R\")")));
        assert_public_hosts_absent(&script);
        // 四类来源分别指向私有镜像的对应子路径。
        assert!(script.contains(&format!(
            "remotes::install_version(\"dplyr\", version = \"1.1.4\", repos = \"{PRIVATE_BASE}/cran\""
        )));
        assert!(script.contains(&format!(
            "remotes::install_url(\"{PRIVATE_BASE}/cran/src/contrib/Archive/oncoPredict/oncoPredict_0.2.0.tar.gz\""
        )));
        assert!(script.contains("BiocManager::install(\"celldex\""));
        assert!(!script.contains("host = "));
    }
}
