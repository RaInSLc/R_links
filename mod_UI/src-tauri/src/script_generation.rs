use crate::models::normalize_cran_mirror_url;
const MAX_GENERATE_METHOD_CHARS: usize = 32;
use crate::logic::*;
use crate::models::{GenerateOptions, InputRules, PackageInput, SearchResult};

#[cfg(test)]
pub fn generate_script(
    input: &str,
    options: &GenerateOptions,
    results: &[SearchResult],
) -> Result<String, String> {
    generate_script_with_remote_versions(input, options, results, true)
}

pub fn generate_script_with_rules(
    input: &str,
    options: &GenerateOptions,
    results: &[SearchResult],
    show_remote_version: bool,
    rules: &InputRules,
) -> Result<String, String> {
    let requested_method = normalize_generate_method(&options.method)?;
    validate_search_results_count(results)?;
    let packages = parse_inputs_filtered(input, rules)?;
    generate_script_inner(
        options,
        results,
        show_remote_version,
        requested_method,
        packages,
    )
}

#[cfg(test)]
pub fn generate_script_with_remote_versions(
    input: &str,
    options: &GenerateOptions,
    results: &[SearchResult],
    show_remote_version: bool,
) -> Result<String, String> {
    let requested_method = normalize_generate_method(&options.method)?;
    validate_search_results_count(results)?;
    let packages = parse_inputs(input)?;
    generate_script_inner(
        options,
        results,
        show_remote_version,
        requested_method,
        packages,
    )
}

pub(crate) fn generate_script_inner(
    options: &GenerateOptions,
    results: &[SearchResult],
    show_remote_version: bool,
    requested_method: &str,
    packages: Vec<PackageInput>,
) -> Result<String, String> {
    if packages.is_empty() {
        return Ok("等待输入...".to_string());
    }
    let results = sanitize_search_results(results);

    // 私有镜像策略不使用用户配置的 CRAN 镜像（脚本里已统一改写为 `{base}/cran`）：
    // 先解析私有镜像，再决定是否校验 `options.mirror`，避免设置里遗留的非 HTTPS
    // 镜像地址无故阻断私有镜像脚本生成。
    // 私有镜像：路由决策与智能路由完全一致（按检索结果选来源），
    // 差别只在于最终把 CRAN/Bioconductor/GitHub 三类地址统一改写为自建镜像。
    let private_mirror = if requested_method == "privateMirror" {
        Some(resolve_private_mirror_base(&options.private_mirror)?)
    } else {
        None
    };
    let mirror = match private_mirror.as_deref() {
        Some(base) => private_cran_repo(base),
        None if options.mirror.trim().is_empty() => "https://cloud.r-project.org".to_string(),
        None => normalize_cran_mirror_url(&options.mirror)?,
    };
    let binary_mirror = is_binary_package_mirror(&mirror);
    let routes_by_results = matches!(requested_method, "auto" | "privateMirror");
    // 私有镜像下所有 CRAN 请求都指向 `{base}/cran`；否则沿用用户配置的 CRAN 镜像。
    let cran_repo = mirror.clone();

    let mut packages_for_verify = if options.append_verify {
        packages.clone()
    } else {
        Vec::new()
    };

    if requested_method == "checkSystem" {
        return generate_check_system_script(&packages);
    }

    let mut output = Vec::new();
    if let Some(base) = private_mirror.as_deref() {
        output.extend(private_mirror_header(base));
    }
    let mut installed_extended_forest = false;
    if options.parallel_install {
        output.push("options(Ncpus = parallel::detectCores())".to_string());
    }
    // RSPM 二进制镜像头部只在真正使用该镜像时输出：私有镜像策略下 repos 已被改写，
    // 再声明 win.binary/mac.binary 会让 R 向源码镜像索取二进制包。
    if binary_mirror && private_mirror.is_none() {
        output.push(format!(
            "# [RSPM 二进制镜像: {mirror} | 由 R 按当前平台选择预编译包]"
        ));
        let user_library = if options.r_lib_path.trim().is_empty() {
            "file.path(path.expand(\"~\"), \"R\", \"library\")".to_string()
        } else {
            format!("\"{}\"", escape_r(options.r_lib_path.trim()))
        };
        output.push(format!(
            "user_library <- {user_library}\nif (!dir.exists(user_library)) dir.create(user_library, recursive = TRUE, showWarnings = FALSE)\n.libPaths(unique(c(user_library, .libPaths())))"
        ));
        output.push(
            "options(pkgType = if (.Platform$OS.type == \"windows\") \"win.binary\" else if (identical(Sys.info()[[\"sysname\"]], \"Darwin\")) \"mac.binary\" else \"source\")"
                .to_string(),
        );
    }
    for package in packages {
        let mut is_cran_archive = false;
        let is_archive_url = starts_with_http_scheme(&package.raw)
            && normalize_github_repository(&package.raw).is_none()
            && package.source_hint.as_deref() != Some("r-forge");
        let is_local_archive = package.source_hint.as_deref() == Some("local");
        if is_archive_url
            && !matches!(
                requested_method,
                "auto" | "privateMirror" | "devtools" | "remotes"
            )
        {
            return Err(format!("安装归档 URL 仅支持智能路由、私有镜像、devtools 或 remotes，不能使用 {requested_method}"));
        }
        let mut value = if is_local_archive
            || matches!(requested_method, "devtools" | "remotes")
            || (routes_by_results && is_archive_url)
        {
            package.raw.clone()
        } else {
            package.name.clone()
        };
        let mut version = package.version.clone();
        let mut method = if is_local_archive {
            "local".to_string()
        } else if routes_by_results && is_archive_url {
            "remotes".to_string()
        } else {
            requested_method.to_string()
        };
        // 私有镜像下，显式输入的 CRAN 归档 URL 同样改写到镜像路径；
        // 映射不了的地址保留原值并显式提示，绝不静默保留公网地址。
        if let (true, Some(base)) = (is_archive_url, private_mirror.as_deref()) {
            rewrite_archive_for_private_mirror(base, &mut value, &mut output);
        }

        let matched_result = (!is_archive_url)
            .then(|| choose_best_result(&package.name, &results, package.source_hint.as_deref()))
            .flatten()
            .filter(|result| {
                package.source_hint.as_deref() != Some("r-forge") || result.source == "r-forge"
            });

        if let Some(best) = matched_result {
            let archive_github_decision = archive_github_decision(
                &package.name,
                best,
                &results,
                options.archive_github_major_gap,
            );
            let best = archive_github_decision
                .as_ref()
                .filter(|decision| decision.use_github)
                .map(|decision| decision.github)
                .unwrap_or(best);
            is_cran_archive = best.source == "cran" && is_cran_archive_result(best);
            let source_label = source_label(&best.source);
            let remote_version = if show_remote_version {
                format!(": v{}", best.latest_version)
            } else {
                String::new()
            };
            if version.is_empty() {
                let status_text = if is_cran_archive {
                    format!("已下架并归档: v{}", best.latest_version)
                } else {
                    format!("已验证{remote_version}")
                };
                output.push(format!("# [{source_label} {status_text} | 自动同步]"));
                if let Some(decision) = archive_github_decision.as_ref() {
                    output.push(decision.comment());
                }
                if (show_remote_version || is_cran_archive)
                    && is_clean_version(&best.latest_version)
                    && best.source != "github"
                {
                    version = best.latest_version.clone();
                }
            } else {
                let status_text = if is_cran_archive {
                    format!("已下架并归档: v{}", best.latest_version)
                } else {
                    format!("最新版本{remote_version}")
                };
                output.push(format!("# [{source_label} {status_text} | 保留指定版本]"));
                if let Some(decision) = archive_github_decision.as_ref() {
                    output.push(decision.comment());
                }
                if best.source == "bioc"
                    && !best.latest_version.is_empty()
                    && best.latest_version != version
                {
                    output.push(format!(
                        "# [提示: Bioconductor 未匹配版本 {version}，将使用 Release]"
                    ));
                }
            }

            if routes_by_results {
                match best.source.as_str() {
                    "biocGit" => {
                        method = "biocGit".to_string();
                        let matched_version = if show_remote_version {
                            best.latest_version.as_str()
                        } else {
                            ""
                        };
                        version = format!("{matched_version}|{}", best.repository);
                    }
                    "bioc" => method = "biocManager".to_string(),
                    "github" => {
                        method = "github".to_string();
                        if !best.repository.is_empty() {
                            value = best.repository.clone();
                        }
                    }
                    "r-forge" => method = "rForge".to_string(),
                    "cran" if is_cran_archive && best.repository.starts_with("https://") => {
                        // 私有镜像按 `{base}/cran/<原 Archive 路径>` 回源缓存归档包：
                        // 能映射就改写 value；映射不了但有干净版本号则改走镜像的
                        // Archive 索引（install_version）；都不行才保留原始 URL 并提示。
                        route_private_archive(
                            private_mirror.as_deref(),
                            &best.repository,
                            &best.latest_version,
                            &mut method,
                            &mut value,
                            &mut version,
                            &mut output,
                        );
                    }
                    "cran-binary" => method = "base".to_string(),
                    "cran" if binary_mirror && package.version.is_empty() => {
                        method = "base".to_string();
                        version.clear();
                    }
                    _ => method = "remotesVersion".to_string(),
                }
            }
        } else if !is_archive_url
            && results
                .iter()
                .any(|result| result.package.eq_ignore_ascii_case(&package.name))
        {
            if package.source_hint.as_deref() != Some("r-forge") {
                output.push("# [提示: CRAN/Bioconductor/GitHub/R-Forge 均未找到]".to_string());
            }
        }

        if routes_by_results && package.source_hint.as_deref() == Some("r-forge") {
            if matched_result.is_none() {
                output.push("# [R-Forge 索引未验证，请确认包在仓库中可用]".to_string());
            }
            method = "rForge".to_string();
            value = package.name.clone();
        }

        if routes_by_results
            && !is_archive_url
            && !is_local_archive
            && !matches!(
                method.as_str(),
                "github" | "biocManager" | "biocGit" | "rForge" | "remotes"
            )
        {
            method = if package.name.contains('/')
                && normalize_github_repository(&package.name).is_some()
            {
                "github".to_string()
            } else if is_clean_version(&version) {
                "remotesVersion".to_string()
            } else {
                "base".to_string()
            };
        }

        // 私有镜像策略下 CRAN 归档包也从私有镜像取（`repos` 已改写为 `{base}/cran`，
        // 检索结果命中的归档包另有 URL 改写，见上方 `private_archive_url`）；
        // 其余情况保持既有口径：公共镜像的归档包固定走官方 CRAN。
        let command_mirror = if private_mirror.is_some() {
            cran_repo.clone()
        } else if is_cran_archive {
            "https://cloud.r-project.org".to_string()
        } else {
            mirror.clone()
        };

        if let Some(comment) = private_mirror
            .as_deref()
            .and_then(|_| private_mirror_gap_comment(&method))
        {
            output.push(comment);
        }

        if is_local_archive {
            output.push(format!(
                "install.packages(\"{}\", repos = NULL, type = \"source\"{})",
                escape_r(&value),
                if options.r_lib_path.trim().is_empty() {
                    String::new()
                } else {
                    format!(", lib = \"{}\"", escape_r(options.r_lib_path.trim()))
                }
            ));
            continue;
        }
        if method == "rForge" && package.name == "gradientForest" {
            // 这里的 repos 会覆盖脚本头部的私有镜像设置，因此必须使用同一份 CRAN 仓库地址。
            output.push(format!(
                "options(repos = c(CRAN = \"{}\"))",
                escape_r(&cran_repo)
            ));
            if !installed_extended_forest {
                output.push("# [先安装 gradientForest 的 R-Forge 依赖 extendedForest]".to_string());
                output.push(generate_command_with_lib(
                    "extendedForest",
                    "rForge",
                    "",
                    options.conditional,
                    &cran_repo,
                    options.install_dependencies,
                    options.r_lib_path.trim(),
                )?);
                if options.append_verify
                    && !packages_for_verify
                        .iter()
                        .any(|item| item.name == "extendedForest")
                {
                    packages_for_verify.push(PackageInput {
                        raw: "extendedForest".to_string(),
                        name: "extendedForest".to_string(),
                        version: String::new(),
                        source_hint: Some("r-forge".to_string()),
                    });
                }
                installed_extended_forest = true;
            }
        }
        if method == "rForge" && package.name == "extendedForest" {
            if installed_extended_forest && package.version.is_empty() {
                continue;
            }
            installed_extended_forest = true;
        }
        if method == "rForge" && package.name == "gradientForest" {
            output.push("# [安装 gradientForest 主包]".to_string());
        }
        output.push(generate_command_from_spec(&CommandSpec {
            value: &value,
            method: &method,
            version: &version,
            conditional: options.conditional,
            mirror: &command_mirror,
            install_dependencies: options.install_dependencies,
            r_lib_path: options.r_lib_path.trim(),
            // GitHub 包通过 `host` 指向私有镜像；其它方法忽略该字段。
            github_host: private_mirror.as_deref(),
        })?);
    }

    let mut script = output.join("\r\n") + "\r\n";
    if options.append_verify && !packages_for_verify.is_empty() {
        let verify = generate_verify_script(&packages_for_verify, options.r_lib_path.trim());
        script.push_str(&verify);
    }
    validate_script_size(&script)?;
    Ok(script)
}

pub(crate) fn is_binary_package_mirror(mirror: &str) -> bool {
    let normalized = mirror.trim().to_ascii_lowercase();
    normalized.contains("packagemanager.posit.co")
        || normalized.contains("posit.co/rspm")
        || normalized.contains("/rspm/")
}

pub(crate) fn generate_check_system_script(packages: &[PackageInput]) -> Result<String, String> {
    let names = packages
        .iter()
        .map(|item| format!("\"{}\"", escape_r(&local_package_name(&item.name))))
        .collect::<Vec<_>>()
        .join(", ");
    let script = format!(
        "# 1. 定义需要检测的包列表\r\n\
         packages_to_check <- c({names})\r\n\r\n\
         # 2. 逐个检测包是否已安装，并尝试加载捕获报错\r\n\
         check_results <- lapply(packages_to_check, function(p) {{\r\n\
         \x20 installed <- requireNamespace(p, quietly = TRUE)\r\n\
         \x20 version <- if (installed) tryCatch(as.character(packageVersion(p)), error = function(e) NA_character_) else NA_character_\r\n\
         \x20 load_error <- NA_character_\r\n\
         \x20 loaded <- FALSE\r\n\
         \x20 if (installed) {{\r\n\
         \x20   loaded <- tryCatch({{\r\n\
         \x20     suppressPackageStartupMessages(library(p, character.only = TRUE))\r\n\
         \x20     TRUE\r\n\
         \x20   }}, error = function(e) {{\r\n\
         \x20     load_error <<- conditionMessage(e)\r\n\
         \x20     FALSE\r\n\
         \x20   }})\r\n\
         \x20 }}\r\n\
         \x20 data.frame(package = p, installed = installed, loaded = loaded, version = version, error = load_error, stringsAsFactors = FALSE)\r\n\
         }})\r\n\r\n\
         # 3. 汇总输出检测结果\r\n\
         check_results <- do.call(rbind, check_results)\r\n\
         print(check_results, row.names = FALSE)\r\n\r\n\
         failed <- check_results[!check_results$installed | !check_results$loaded, ]\r\n\
         cat(sprintf(\"\\n=== 检测完成: %d/%d 包可正常加载 ===\\n\", sum(check_results$installed & check_results$loaded), nrow(check_results)))\r\n\
         if (nrow(failed) > 0) {{\r\n\
         \x20 cat(\"以下包未安装或加载报错：\\n\")\r\n\
         \x20 print(failed, row.names = FALSE)\r\n\
         }}\r\n"
    );
    validate_script_size(&script)?;
    Ok(script)
}

pub(crate) fn generate_verify_script(packages: &[PackageInput], r_lib_path: &str) -> String {
    let names = packages
        .iter()
        .map(|item| format!("\"{}\"", escape_r(&local_package_name(&item.name))))
        .collect::<Vec<_>>()
        .join(", ");
    let versions = packages
        .iter()
        .map(|item| format!("\"{}\"", escape_r(&item.version)))
        .collect::<Vec<_>>()
        .join(", ");
    let lib = if r_lib_path.is_empty() {
        "NULL".to_string()
    } else {
        format!("\"{}\"", escape_r(r_lib_path))
    };
    format!(
        "\r\n# ===== 安装结果验证 =====\r\n\
         packages <- c({names})\r\n\
         expected_versions <- c({versions})\r\n\
         verify_lib <- {lib}\r\n\
         results <- mapply(function(p, expected) {{\r\n\
         \x20 installed <- requireNamespace(p, quietly = TRUE, lib.loc = verify_lib)\r\n\
         \x20 ver <- if (installed) tryCatch(as.character(packageVersion(p, lib.loc = verify_lib)), error = function(e) NA_character_) else NA_character_\r\n\
         \x20 loaded <- installed && tryCatch({{ suppressPackageStartupMessages(library(p, character.only = TRUE, lib.loc = verify_lib)); TRUE }}, error = function(e) FALSE)\r\n\
         \x20 version_ok <- !is.na(ver) && (!nzchar(expected) || ver == expected || startsWith(ver, paste0(expected, \".\")))\r\n\
         \x20 if (installed && loaded && version_ok) {{\r\n\
         \x20   cat(sprintf(\"[OK] %s (v%s)\\n\", p, ver))\r\n\
         \x20   return(TRUE)\r\n\
         \x20 }} else {{\r\n\
         \x20   cat(sprintf(\"[FAIL] %s (expected=%s, actual=%s, loaded=%s)\\n\", p, expected, ifelse(is.na(ver), \"missing\", ver), loaded))\r\n\
         \x20   return(FALSE)\r\n\
         \x20 }}\r\n\
         }}, packages, expected_versions, SIMPLIFY = TRUE)\r\n\
         cat(sprintf(\"\\n=== 验证完成: %d/%d 包安装成功 ===\\n\", sum(results, na.rm=TRUE), length(results)))\r\n"
    )
}

pub(crate) fn normalize_generate_method(value: &str) -> Result<&'static str, String> {
    if value.len() > MAX_GENERATE_METHOD_CHARS
        || value.chars().any(|character| character.is_control())
    {
        return Err("安装方式无效".to_string());
    }
    match value.trim() {
        "auto" => Ok("auto"),
        "privateMirror" => Ok("privateMirror"),
        "devtools" => Ok("devtools"),
        "remotes" => Ok("remotes"),
        "github" => Ok("github"),
        "base" => Ok("base"),
        "version" => Ok("version"),
        "biocManager" => Ok("biocManager"),
        "checkSystem" => Ok("checkSystem"),
        _ => Err("不支持的安装方式".to_string()),
    }
}
