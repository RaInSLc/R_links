# CHANGELOG

## [2026-12-06 16:10:00 +08:00] - 清理公开仓库多余追踪条目并精简 README 为用户使用指南

- 忽略规则：整理根目录 `.gitignore`，移除 `.gitignore` 自身误忽略项，将 `报告/`、`.agents/`、`.ai-iter/`、`.codex/`、`AGENTS.md` 等 AI 协作过程文件统一纳入忽略。
- 仓库清理：使用 `git rm --cached` 从 Git 追踪中移除 `.agents/`、`报告/` 下 15 个历史文件与 `AGENTS.md`（本地磁盘文件完整保留，不受任何影响），公开仓库根目录仅保留 `.github/`、`mod_UI/`、`.gitignore`、`CHANGELOG.md`、`LICENSE`、`README.md`。
- 文档优化：重写 `README.md`，移除所有编译与开发环境配置说明，聚焦下载安装、三步快速上手、实用功能、常见问题与非商用许可说明。

## [2026-12-06 16:04:00 +08:00] - GitHub 仓库设为公开并完成自动更新全链路验收

- 仓库设置：已将 `https://github.com/RaInSLc/R_links` 可见性切换为 Public；核对非商用许可（PolyForm Noncommercial License 1.0.0）与 Release `v0.2.47 Latest` 展示正常。
- 自动更新验收：实测 `node scripts/verify_updater.mjs --post-release`（含私钥↔公钥同源校验）全部通过（exit 0）；匿名端点 `releases/latest/download/latest.json` 返回 HTTP 200（`version = 0.2.47`），并成功下载 `R.Package.Command.Center_0.2.47_x64-setup.exe`（3,868,023 字节）通过 minisign 签名验签。
- 文档：操作记录保存至 `报告\ai_docs\操作记录\2026-12-06_操作记录_仓库公开与自动更新全链路验收.md`。

## [2026-12-06 15:52:00 +08:00] - 闭环断口收口：修复 updater 严检反转、同步本地产物与清理残留

- 自动更新校验：修复 `mod_UI\scripts\verify_updater.mjs` 第 341/350 行 `report(strict, ...)` 布尔反转缺陷（改为 `report(!strict, ...)`），消除 `--post-release` 严格模式下误放行远端 HTTP 404/网络异常的假闭环；新增 `mod_UI\scripts\verify_updater.test.mjs` 3 个回归用例。
- 本地打包脚本：`mod_UI\scripts\build_local.mjs` 新增 `--portable-only` / `--no-bundle` 模式，并为 `publishFixedNamePortable` 增加 SHA-256 幂等跳过，同步 `release\portable-latest.txt` 至 `0.2.47` 并移除过期的 `0.2.46` `release\latest.json`。
- 规模门禁：下调 `mod_UI\scripts\check_source_size.mjs` 4 个文件的超长行基线（删除 `search_multi.rs`，`AppContent.tsx` 6→5、`ReportActions.tsx` 7→1、`useAppActions.ts` 8→7）。
- 工作区卫生：清理 `mod_UI\*.log`（24 个），归档 `mod_UI\报告\` 与 `报告\` 根目录 6 个旧脚本至 `报告\legacy\`。
- 验证：`node --test scripts/verify_updater.test.mjs` 3/3 通过；`npm run check:size`（0 下调提示）、`npm run lint`、脚本语法检查与 `--pre-release` 通过；`--post-release` 已按预期真实拦截远端 404。

## [2026-12-06 15:46:00 +08:00] - 项目全景梳理与闭环评估（只读核验）

- 范围：梳理 `mod_UI`（v0.2.47，提交基线 `790a7ae`）与 `报告\` 目录结构、前后端架构、质量门禁、远端发布/自动更新链路与本地 `release\` 交付产物，未修改产品源码。
- 实测：`npm run check:size` 通过（4 个文件基线可下调）；`npm run lint` 0 error / 0 warning；`npm test -- --run` 22 文件 / 297 用例全通过；`cargo fmt -- --check` 0 差异；版本号 3 处一致（`0.2.47`）。
- 关键发现：核心业务与质量门禁已闭环，但自动更新链路存在 2 处实测断口——`mod_UI\scripts\verify_updater.mjs` 第 341/350 行 `report(strict, ...)` 布尔反转缺陷导致严格模式误放行 404，以及 GitHub 仓库/远端 `latest.json` 匿名访问返回 HTTP 404；另 `release\portable-latest.txt` 与 `latest.json` 仍停留在 `0.2.46`，与 `0.2.47` portable EXE 错位。
- 文档：完整评审保存至 `报告\ai_docs\评审\2026-12-06_评审_R_links项目全景梳理与闭环评估.md`。

## [2026-12-04 15:49:02 +08:00] - 落盘既有未提交优化工作并恢复 CI 全绿

- 背景：此前 0.2.44–0.2.46 的功能改动一直停留在工作区未提交，导致已提交的 HEAD 实际无法编译（`DependencyNode.reason/repository`、`failure_kind`、`diagnostic_summary` 等仅存在于未提交代码），CI 在 clippy 阶段报编译错误。本轮把构成 0.2.47 构建的真实代码落盘。
- 内容：纳入依赖重试（`dependency_retry`）、失败契约（`search_failure`/`FailureDetails`/`failureContract`）、请求预算与响应守卫（`search_json_budget`/`search_response_guard`/`search_text_budget`）、缓存指标与集成策略/性能测试，以及相关前后端测试。
- 规模：`check:size` 因格式化后 `search_context.rs` 达 514 行，将其内联测试抽到 `search_context_tests.rs`（`#[path]` 子模块）；全仓 `cargo fmt` 通过。
- 排除项：`.ai-iter/`、`mod_UI/报告/` 等 AI 过程产物未纳入提交。
- 验证：`cargo fmt -- --check` 0 差异；`cargo clippy --all-targets --locked -- -D warnings` 通过；`cargo test --lib` 353 passed / 4 ignored；`npm run lint` 通过；`npm test -- --run` 297 passed；`npm run check:size` 通过。

## [2026-12-04 15:36:35 +08:00] - 拆分超限文件以恢复源码规模门禁

- 背景：按 rustfmt 1.96.0 格式化后，`ai_client.rs` 由 493 增至 525 行、`search_orchestration.rs` 由 477 增至 512 行，超过 500 行上限，`check:size` 失败。
- 拆分：将 `ai_client.rs` 的内联 `mod tests` 抽到 `ai_client_tests.rs`（`#[path]` 子模块）；将 `search_orchestration.rs` 的内联 `cache_lookup_tests` 抽到 `search_orchestration_cache_tests.rs`。仅移动测试代码，业务逻辑不变。
- 验证：`node scripts/check_source_size.mjs` 通过；4 个文件 `rustfmt --check` 通过；`cargo test --lib` 353 passed / 4 ignored。

## [2026-12-04 15:30:49 +08:00] - 固定 CI 到 Rust 1.96.0 并修复 rustfmt 阻塞

- CI/Release：`.github/workflows/ci.yml` 与 `release.yml` 的 `dtolnay/rust-toolchain@stable` 固定为 `@1.96.0`，与本地工具链一致，消除 1.96→1.100 的 rustfmt 行为漂移。
- 格式化：按 rustfmt 1.96.0 重新格式化 17 个已提交 Rust 文件（`ai_client`、`settings_model`、`search_sanitize`、`search_orchestration` 等），仅调整排版、不变更语义。
- 注意：其中 8 个文件存在本轮之前遗留的未提交改动（WIP），本轮只把「HEAD 版本的格式化结果」写入提交，工作区里这些文件的未提交内容保持不变，未被纳入提交。
- 说明：tag `v0.2.47` 移动到本提交并重新推送，以让 CI / Release 在格式化后的代码上重跑。

## [2026-12-03 21:27:39 +08:00] - 采用非商业许可（PolyForm Noncommercial 1.0.0）

- 许可：新增根目录 `LICENSE`，采用 **PolyForm Noncommercial License 1.0.0**，允许个人学习、研究、测试与非商业组织在非商业目的下使用/修改/分发，禁止任何商业用途；含 `Required Notice: Copyright (c) 2026 RaInSLc`。
- 元数据：`mod_UI/package.json` 与 `package-lock.json` 增加 `"license": "SEE LICENSE IN LICENSE"`；`mod_UI/src-tauri/Cargo.toml` 增加 `license-file = "../../LICENSE"`（`cargo metadata` 解析通过）。
- 文档：`README.md` 新增「9. 许可证（仅限非商业用途）」说明，并注明该许可属于「源码公开、禁止商用」，非 OSI 开源许可，商业使用需书面授权。
- 说明：本轮仅新增许可与文档、未改动代码逻辑，未递增版本号（仍为 0.2.47）。

## [2026-12-03 16:34:03 +08:00] - 0.2.47 portable 构建（私有镜像精简版）

- 版本同步：`mod_UI/package.json`、`package-lock.json`、`src-tauri/tauri.conf.json`、`Cargo.toml`、`Cargo.lock` 由 0.2.46 递增至 0.2.47。
- 构建：在 `mod_UI` 下直接调用 `node node_modules/@tauri-apps/cli/tauri.js build --no-bundle`（继承完整环境，规避 npm 剥离 TEMP/TMP 导致的 LNK1104）；frontend `tsc && vite build` 通过，release profile 约 1m01s 编译完成。
- portable：`release\R_Package_Command_Center_0.2.47_portable.exe`，13,799,936 字节，SHA-256 `829f019b6bb602aa630665c5f4b389ac0fc3ec2aeb6768ca40f20f30f6680ea3`；同步覆盖固定名 `release\R_Package_Command_Center_portable.exe`。
- 冒烟：启动新 EXE 持续运行 12 秒未退出，测试结束后已关闭，残留 `mod_ui` 进程为 0；stdout/stderr 无输出错误。
- 说明：本轮仅生成免安装 portable EXE，未生成 MSI/NSIS 安装器与 updater 签名产物（无发布要求）。

## [2026-12-03 16:28:09 +08:00] - 私有镜像脚本精简：setup.R 一行接管 + 子目录 GitHub 包名修复

- 私有镜像头部：参考 home_download `readme-mirror.md`，脚本头部由内联的 `options(repos/BioC_mirror/timeout)`、`Sys.setenv(BIOCONDUCTOR_CONFIG_FILE)`、`Sys.setenv(R_BIOC_CONFIG_URL)` 四行，收敛为一行 `source("{base}/setup.R")`；由镜像端脚本一次性接管 CRAN、Bioconductor 与 GitHub，输出显著精简。
- GitHub 路由：私有镜像下 `install_github()` 不再传 `host`，改由 `setup.R` 改写 `remotes` 内部 `build_url` 完成路由（符合 README 第 2.5 节）；历史解析仍保留带 `host` 旧命令的兼容识别。
- 子目录包名：修复 `bnprks/BPCells/r` 之类 GitHub 子目录包把包名误取为末尾子目录 `r` 的问题；新增 `github_repo_name`，条件安装、验证与历史包名统一取仓库名 `BPCells`，并以 `(?:/segment)+` 正则让子目录 `install_github` 可被历史记录识别。
- 测试：更新私有镜像回归（头部仅含 setup.R、GitHub 无 host、混合来源统一走镜像），新增子目录 GitHub 包用例；`cargo test --lib` 353 passed / 4 ignored，`node scripts/check_source_size.mjs` 通过。
- 未执行：本轮仅改动后端脚本生成逻辑，未改前端源码，故未运行前端测试；未做打包与 EXE 冒烟（无版本递增与发布要求）。

## [2026-12-01 18:15:03 +08:00] - mod_UI 二次复审优化增强：设置节流、列表分页、算法索引与严格 updater

- 设置编辑：新增安全的 `userPreferences` localStorage 适配器，对主题、字体、字号、生态、方法和输入偏好执行枚举/范围校验；设置文本字段保留编辑态，改为失焦或显式保存，并以 dirty 状态提示未保存修改；Pip/Conda/R 二进制源配置只在提交时更新后端和本地偏好。
- 缓存与多生态：缓存设置页新增筛选、每页 100 条分页和稳定条目键；导入设置的 Pip Index/Conda channel 归一化保持前后端边界一致，配置备份导出改用安全偏好读取。
- Rust 性能：`deduplicate_search_inputs` 改用规范化身份键与 `HashSet`；依赖队列使用待处理根索引，根归属传播拆为反向邻接 worklist，避免重复扫描队列和全边循环。
- 发布与 updater：`verify_updater.mjs` 增加 `--post-release`/`--strict` 严格模式，发布后下载目标资产并执行签名验签；私钥探针和远端验签临时文件均限定在项目内并清理；Release workflow 改为发布后严格校验。`portable-latest.txt` 增加源码 commit、dirty 状态、构建命令、Node/Rust/Tauri CLI 版本等来源证明。
- 验证：`npm test -- --run` 22 个文件、297 个用例通过；`npm run build`、`npm run lint`、`npm run check:size`、Node 脚本语法检查、严格 updater 模拟失败回归、`git diff --check` 通过；`cargo test --locked` 356 passed / 4 ignored，`cargo clippy --all-targets --locked -- -D warnings` 通过。`cargo fmt -- --check` 仍受既有 WIP 格式差异阻断，本轮未格式化无关文件。

## [2026-12-01 16:37:22 +08:00] - mod_UI Rust 门禁收敛与 0.2.46 portable 构建

- Rust 测试结构：将共享缓存性能基准拆至 `integration_performance_tests.rs`，将共享 JSON 缓存回归拆至 `search_http_shared_json_tests.rs`；源码规模门禁当前通过。
- Rust 质量：修复可控 Clippy 阻断项，包括依赖函数参数说明、复杂缓存类型别名、可折叠条件、测试断言/读取量和冗余闭包；严格 Clippy 当前通过。
- 测试：Rust 全量 356 passed / 4 ignored，4 个集成基准通过；前端 297/297、构建和 Lint 通过。
- 版本同步：`mod_UI/package.json`、`package-lock.json`、`src-tauri/tauri.conf.json`、`Cargo.toml`、`Cargo.lock` 由 0.2.45 递增至 0.2.46。
- 构建：`npm run package:local` 成功生成 0.2.46 MSI、NSIS、签名文件、`latest.json` 和 portable EXE。
- portable：`release\R_Package_Command_Center_0.2.46_portable.exe`，13,766,144 字节，SHA-256 `fab687179ddeb401a92bdec4f05c8f9688ab70120c76c1faeaa7e19ddc56bae7`；启动后持续运行 15 秒，测试结束后无残留 `mod_ui` 进程。
- 门禁：`cargo fmt -- --check` 仍显示既有 WIP 文件格式差异；updater 本地签名和清单通过，远端清单检查本轮因网络超时未能确认。

## [2026-12-01 15:29:59 +08:00] - mod_UI 多生态检索契约增强与 0.2.45 portable 构建

- 多生态设置：Rust `Settings::normalized` 新增 Pip Index 归一化与 Conda channel 校验，拒绝非 HTTPS、凭据、查询/片段、上级路径和非法 channel；前端公共设置与导入设置同步清洗。
- 多生态请求：Pip/Conda 元数据请求统一使用请求预算、主机并发许可、取消/截止时间和 8 MiB 响应体边界；响应体读取期间保持主机许可，补充截止时间和失败契约回归。
- 测试：新增 Pip/Conda 设置安全边界、Pip Index/Conda channel 前端清洗、多生态截止时间请求回归；全量前端 297/297、Rust 352 passed / 4 ignored，4 个集成基准重跑通过。
- 版本同步：`mod_UI/package.json`、`package-lock.json`、`src-tauri/tauri.conf.json`、`Cargo.toml`、`Cargo.lock` 由 0.2.44 递增至 0.2.45。
- 构建：`npm run package:local` 成功生成 0.2.45 MSI、NSIS、签名文件、`latest.json` 和 portable EXE；本地签名与内置公钥 key id 匹配。
- portable：`release\R_Package_Command_Center_0.2.45_portable.exe`，13,766,144 字节，SHA-256 `20c4f3b0d406088b124df1211c03ccde87c54ff9dfef367bf97fe672464d9ccc`；启动后持续运行 15 秒，测试结束后无残留 `mod_ui` 进程。
- 门禁：`npm run check:size` 仍被既有 WIP 两个超 500 行 Rust 测试文件阻断；updater 本地签名和清单通过，但远端 `latest.json` 当前 HTTP 404，需发布 Release 后复验。

## [2026-12-01 11:50:32 +08:00] - mod_UI 优化增强与 0.2.44 portable 构建

- 前端增强：`HistoryView` 对历史记录列表增加每页 100 条的分页渲染，保留当前筛选结果的跨页选择、复制、导出和批量删除语义；新增 205 条记录分页回归。
- 报告页增强：`ReportResultsTable` 缓存结果统计、行身份映射和展开集合，减少每次渲染的重复过滤/映射；`ReportView` 直接渲染 `ReportActions`，避免每次渲染创建包装组件。
- 版本同步：`mod_UI/package.json`、`package-lock.json`、`src-tauri/tauri.conf.json`、`Cargo.toml`、`Cargo.lock` 由 0.2.43 递增至 0.2.44。
- 验证：前端 295/295 测试、`npm run build`、`npm run lint`、`cargo test --locked`（349 passed / 4 ignored）、4 个 ignored 集成基准、`cargo check --locked` 通过；`npm run check:size` 仍被既有 WIP 的 `integration_baselines.rs` 633 行和 `search_http_shared_tests.rs` 623 行阻断，`cargo fmt -- --check` 与严格 Clippy 仍存在既有 WIP 阻断项。
- 构建：`TAURI_SIGNING_PRIVATE_KEY_PATH` 指向项目内签名密钥，`npm run package:local` 成功生成 0.2.44 MSI、NSIS、签名文件、`latest.json` 和 portable EXE；本地签名与公钥 key id 匹配。
- portable：`release\R_Package_Command_Center_0.2.44_portable.exe`，13,745,152 字节，SHA-256 `02d1f99e86fb5da357f6a65143f83b4c7953686886f3e686309b5e15c42a9eed`；启动后持续运行 15 秒，测试结束后已关闭进程，剩余 `mod_ui` 进程为 0。
- updater：本地清单和两份安装包签名验证通过；GitHub 远端 `latest.json` 尚未上传，`https://github.com/RaInSLc/R_links/releases/latest/download/latest.json` 当前返回 HTTP 404，需发布 Release 资产后再次执行普通模式 updater 校验。

## [2026-11-30 23:08:22 +08:00] - mod_UI 全面优化空间分析

- 范围：基于当前工作区审查 React/TypeScript 前端、Tauri/Rust 搜索与依赖解析、缓存存储、AI、测试、构建、CI/CD 和自动更新链路；未修改产品源码或用户已有 WIP。
- 结论：前端 294/294 测试、Lint、构建、Rust 349 测试与 4 个 ignored 集成基准、Tauri no-bundle 构建通过；源码规模门禁、Rust fmt、Clippy 和远端 updater `latest.json` 404 仍为交付阻断项。
- 文档：完整分析保存至 `报告/ai_docs/分析/2026-11-30_分析_mod_UI优化空间.md`，操作记录保存至 `报告/ai_docs/操作记录/2026-11-30_操作记录_mod_UI优化空间分析.md`。

## [2026-11-29 12:32:00 +08:00] - mod_UI 发布工程：0.2.43 补打包

- 0.2.43 补打：HEAD a5cce96 包含 046f7ec…a5cce96 共 7 个功能精简 commit（设置页收纳、数值/过滤项折叠、缓存操作收敛、devtools/version 默认隐藏、报告页诊断折叠、useAppActions 拆行修复等），而 release 最新 0.2.42 对应更早的 ebb756f，故补打 0.2.43。
- 版本号 0.2.42 → 0.2.43（6 处：package.json、package-lock.json 顶层与 packages.""、tauri.conf.json、Cargo.toml、Cargo.lock 的 mod_ui 包）。
- 基于干净 HEAD 构建：`git worktree add scratch/release-worktree-0.2.43` 出独立 worktree，`npm ci` 后执行 `npm run package:local`，主工作区 57 条 WIP（依赖重试在途）未编入产物。
- 签名：TAURI_SIGNING_PRIVATE_KEY_PATH 指向 `mod_UI/tauri.key.regenerated`（0.2.42 同钥）；setup/msi 的 .sig 生成成功。
- 产物回拷至 release/：带版本号 portable、固定名 portable（覆盖 0.2.42）、portable-latest.txt、setup.exe+.sig、msi+.sig、latest.json（0.2.43）。0.2.42 带版本号产物与 sig 保留不动。
- 验证：portable-latest.txt sha256 与实测一致；latest.json version=0.2.43 且签名串非空；固定名 portable 冒烟启动正常。
- 工作区约束：CHANGELOG.md 为 WIP 文件，本条目以「HEAD+纯本任务编辑」patch 法 hunk 级暂存，WIP 大段未混入；提交后 `git status --short` 保持 57 条基线。

## [2026-11-28 12:17:00 +08:00] - mod_UI：useAppActions 参数对象拆行修复 max-len warning（QA 收尾）

- `AppContent.tsx` useAppActions 调用参数对象由单行 683 字符拆为每属性一行（42 个顶层属性、-1/+44 行），属性顺序与闭包内容逐字不变，仅加换行缩进；`git show 046f7ec^` 核对该行开工前仅 70 字符，系 56059fd 真值源统一时引入。
- `scripts/check_source_size.mjs` 棘轮基线：AppContent.tsx 超 200 字符行 12 → 6（拆行后实测 6，只降不升）；该文件为 WIP，用「HEAD+纯本任务编辑」patch 法 hunk 级暂存，WIP 的 ReportOverview/ReportView 基线改动未混入（staged grep 0 命中）。
- 验证：`npm run lint` 退出 0（0 error / 0 warning）；`npm test -- --run` 294/294；`npm run build` 成功；`npm run check:size` 仅剩 2 个既有 WIP 红灯。AppContent.tsx 暂存内容 grep 复核 WIP hunk（onDependencyGraphChange/onRetryResults）0 命中。

## [2026-11-28 12:05:00 +08:00] - mod_UI 功能精简 P1：报告页诊断展示收进折叠区

- `ReportOverview.tsx`：检索耗时分解收进 `<details>` 折叠（summary 含"后端真实阶段计时"说明）；任务摘要/智能建议/失败分类主层展示不动。WIP 的 `FailureDetails` 行（import 与组件替换）未触碰、未暂存——staged 内容经 `git diff --cached` 逐行核对：仅含耗时分解 hunk，failure-breakdown 行在 HEAD 语境中完整保留。
- `DependencyViews.tsx`：依赖图侧栏「反向依赖分析 (CRAN)」收进折叠（刷新按钮保留）；依赖清单页「依赖诊断」notice 收进「依赖诊断（N 项提示）」折叠。WIP 的 `selectedNode.reason` 解析说明行未触碰、未暂存（staged grep 0 命中）。
- 诊断导出（onExportDiagnostics）入口保留原位不动；本轮仅收纳报告页内只读诊断展示，不改任何数据逻辑。
- 验证：`npm test -- --run` 22 文件 294 用例全过；`npm run build` 成功；`npm run check:size` 本轮触碰文件 0 违规（仍仅 2 个既有 WIP 红灯）；`cargo test -j 1` → 349 passed / 0 failed / 4 ignored（Rust 无代码改动）。
- 工作区约束：ReportOverview/DependencyViews 为 WIP 文件，采用「HEAD + 纯本任务编辑重建 patch → git apply --cached」方式 hunk 级暂存（WIP 行与改动行在合并 hunk 中相邻，手工分 hunk）；提交后 `git status --short` 保持 57 条基线。

## [2026-11-28 12:00:30 +08:00] - mod_UI 功能精简 P1：devtools/version 安装策略默认隐藏（method 9 → 7 可见）

- 语义：默认隐藏不是删除。`Method` 联合类型、`GenerateOptions`、历史记录反推链与 Rust `normalize_pinned_methods` 白名单（9 个全保留）均不动；旧 settings.json 残留的 devtools/version pin 不被过滤，兼容旧配置。
- `types.ts`：methods 数组项新增展示标记 `hidden?: boolean`（devtools/version 标 true，注释说明与 remotes/同步远程版本语义重叠）；导出 `visibleMethods = methods.filter(!hidden)`。
- `WorkspaceStrategyPanel.tsx`：策略抽屉方法卡片与 pin chips 改用 `visibleMethods` 渲染（可见 9 → 7）；主面板常用策略网格对 `pinnedMethods` 中的 hidden 项跳过渲染（不崩溃、方法值仍合法）。
- `settingsSanitize` 导入校验仍用完整 `methods`（9 个）——旧配置含 devtools/version 时导入不报错。
- 验证：`npm test -- --run` 294 用例全过；`npm run build` 成功；`npm run check:size` 仅 2 个既有 WIP 红灯。

## [2026-11-28 12:00:00 +08:00] - mod_UI 功能精简 P1：设置页收纳（可见设置项 -5、高级折叠与缓存操作收敛）

- T10 开关 UI 归一（可见设置项 -5）：策略抽屉（工作台「配置策略」）成为安装策略开关唯一入口。设置页 `SettingsStrategyPanel` 删除条件安装/安装依赖/同步远程版本 3 个开关（留说明文案），`SettingsNetworkPanel` 删除全量检索开关，`CacheSettingsPanel` 删除使用包结果缓存开关；对应 props 与 `SettingsViewProps` 传递链同步清理。`onConditionalChange`/`onInstallDependenciesChange`/`onShowRemoteVersionChange`/`onFullSearchChange`/`onUseCacheChange` 经 grep 确认仍被工作台策略抽屉（7 开关齐全）使用，AppContent 传递链保留不动；`onVerifyInstallChange`/`onParallelInstallChange` 本就只在抽屉使用。
- T11 数值/过滤项收进「高级」折叠（复用 `details/summary` 模式，数值组件与校验逻辑不动）：`InputRulesPanel` 空格分割/自定义排除正则/自定义排除关键词 3 项收进「高级过滤」，separators/去除引号/去除 c()/注释字符留在主层；`SettingsNetworkPanel` 搜索并发上限收进「高级网络设置」；`SettingsStrategyPanel` Archive 阈值收进「高级策略参数」、依赖深度/节点数收进「高级依赖参数」（仍随启用依赖解析条件渲染）；`CacheSettingsPanel` 最大缓存条数收进「高级缓存设置」。
- T12 缓存操作收敛：主界面保留刷新列表/导出共享缓存/导入共享缓存/条目数与「清除缓存」；「清理失效项」与逐条「删除」按钮（含缓存条目列表）收进「高级缓存操作」折叠。后端三条清缓存命令（clear_package_cache/clear_invalidated_cache/delete_package_cache_entry）一个未删。
- 测试同步：`App.test`「设置页策略开关」改经工作台策略抽屉切换并断言 save_settings 快照；`SettingsView.test` 缓存页改为断言「使用包结果缓存」开关不再存在（已收敛至抽屉）；`privateMirror.test` 删除已不存在的 onFullSearchChange 显式 prop。
- 验证：`npm test -- --run` 22 文件 294 用例全过；`npm run build` 成功；`npm run check:size` 仍仅 2 个既有 WIP 红灯。

## [2026-11-28 11:44:00 +08:00] - mod_UI 功能精简 P1：五个策略开关统一为 settings 单一真值源

- 根因：conditional/installDependencies/showRemoteVersion/verifyInstall/parallelInstall 五个开关存在双真值源——一套在 settings（持久化），一套是 AppContent 平行 useState（初值读 localStorage `rlinks_conditional` 等 5 键，脚本生成实际使用这套）。绕过 onXxxChange 的路径（如"恢复默认"走 replaceSettingsFromUser）只重置 settings 不动平行 state，造成两套真值漂移；其中 verifyInstall/parallelInstall 此前根本不在 Settings 结构里。
- T07（Rust）：`settings_model.rs` 的 `Settings`/`Default`/`normalized()`/`PublicSettings`/`public_view()` 五处各新增 `verify_install`/`parallel_install`（均带 `#[serde(default)]`，旧 settings.json 缺字段回落 false，与 GenerateOptions 默认一致）；`settings_storage.rs` 的 `StoredSettings`/`into_settings`/`from_settings` 三处同步补齐（`#[serde(default = "default_false")]`，旧存档兼容）。
- T08（前端类型镜像）：`types.ts` 的 `Settings`/`defaultSettings`、`utils-types.ts` 的 `PublicSettings`、`utils-sanitize.ts` 的 `sanitizePublicSettings`（safeBoolean 补齐）、`settingsSanitize.ts` 的 `sanitizeImportedSettings`（booleanValue 回退当前值）、`useSettings.ts` 的 `settingsFromPublicSettings` 五处同步加字段。
- T09（真值源合一）：`AppContent.tsx` 删除 5 个平行 useState 及其 localStorage 读写（5 个 `rlinks_*` 旧键静默废弃，不迁移不删除），5 个值改从 settings 解构，setter 统一为 `updateAndPersistSettings` 单写路径（"恢复默认"从此自动覆盖五个开关）；`useScriptGeneration.ts` 删除 5 个独立布尔参数，改从 settings 解构（verifyInstall 解构为 appendVerify），invoke options 与两处依赖数组同步，120ms 防抖与 requestSeq 门控不变；`useAppActions` 接口不变（applyHistoryRecord 仍经 setter 恢复历史开关，现自动持久化）。
- 测试锁定：新增 `settingsTruthSource.test.ts` 8 用例——sanitizePublicSettings 缺字段回落/透传、settingsFromPublicSettings 透传、sanitizeImportedSettings 回退语义、默认值契约、`replaceSettingsFromUser`（恢复默认）整份替换后五开关回默认值、脚本生成把 settings.verifyInstall 映射为 appendVerify；同步更新 `useSettings.test.ts`/`SettingsView.test.tsx`/`App.test.tsx`/`privateMirror.test.tsx`/`useSearch.test.ts` 的既有 fixture 与 mock（App.test 的 save_settings mock 改为回显保存快照，模拟真实后端行为）。
- 验证：`npm test -- --run` 22 文件 294 用例全过（286 基线 + 8 新增，0 失败）；`npm run build` 成功；`cargo test -j 1` → 349 passed / 0 failed / 4 ignored（退出 0）；`npm run check:size` 仍仅剩 2 个既有 WIP 红灯。
- 工作区约束：非 WIP 文件整文件暂存；`AppContent.tsx`/`utils-types.ts`/`utils-sanitize.ts`/`useSettings.ts`/`useSearch.test.ts`/`useSettings.test.ts` 按 hunk 级暂存（已核对 `git diff --cached` 不含 WIP 的 onDependencyGraphChange/onRetryResults/STATUS_VALUES/DependencyNode reason 等 hunk），既有 WIP 全部原样保留。

## [2026-11-28 11:28:00 +08:00] - mod_UI 功能精简 P0：报告按钮收纳与 A-Z 冗余按钮删除

- `WorkspaceInputActions.tsx`：删除与「排序」按钮同绑 `sortInputAlphabetical` 的冗余「A-Z」按钮（输入区操作按钮 11 → 10，功能无损失）。
- `ReportActions.tsx`：次要操作收进下拉，主界面保留高频出口——合并指令、复制选中(N)、复制全部指令、复制为脚本、打开来源网页、重试全部失败、重试异常 + 2 个下拉入口；「复制未找到/复制包名/复制 R 向量/复制 JSON/复制摘要」收进「复制」下拉（`details/summary` 模式，同 `AppPages` 侧栏快捷键实现），「导出 CSV/MD/renv.lock/DESCRIPTION」收进「更多导出」下拉。全部 onClick 逻辑与序列化函数逐字保留；`COMMAND_PENDING_BLOCKED_ACTIONS`（copy-selected/copy-all/copy-script/export-csv）的 `data-action` 标记随按钮原样迁移，安装命令未生成时的拦截行为不变。
- 规模：`ReportActions.tsx` 202 → 290 行（≤500 门禁内）；借重排把超 200 字符行从基线 7 降至 1（棘轮只降不升）。
- 验证：`npm test -- --run` 21 文件 286 用例全过（未新增失败、未改任何测试文件）；`npm run build` 成功；`npm run check:size` 仍仅剩 2 个与本轮无关的既有 WIP 红灯。
- 工作区约束：仅暂存 `WorkspaceInputActions.tsx`、`ReportActions.tsx` 与本段 CHANGELOG，既有 WIP 未触碰。

## [2026-11-28 11:22:00 +08:00] - mod_UI 功能精简 P0：删除死代码命令 execute_r_script 与 ai_chat

- 范围：注册表命令数 40 → 38。删除 `commands_settings::execute_r_script`（应用内唯一的本地任意 R 代码执行原语，无 UI 入口、无调用者，属安全面收缩）与 `commands_ai::ai_chat`（无前端调用者，职责已被 `ai_analyze_search` 覆盖）。
- `commands_settings.rs`：删除 `ScriptExecutionResult` 结构、`execute_r_script` 函数及 `MAX_RSCRIPT_BYTES`/`std::process::{Command, Stdio}` 导入；`state.rs`：删除仅被该函数使用的 `MAX_RSCRIPT_BYTES` 常量；`commands_ai.rs`：删除 `ai_chat` 函数及随之不再使用的 `AiMessage` 导入，`require_ai_enabled`（`ai_analyze_search` 仍用）与 `AiChatResult` 导入保留。
- 验证：`npm test -- --run` 21 文件 286 用例全过（与改动前基线一致）；`npm run build` 成功；`cargo test -j 1` → 349 passed / 0 failed / 4 ignored（退出 0，0 警告）；`npm run check:size` 仅剩 2 个既有 WIP 红灯（`integration_baselines.rs` 633 行、`search_http_shared_tests.rs` 623 行，与本轮无关），本轮触碰的 `ReportActions.tsx` 超 200 字符行由基线 7 降至 1。
- 工作区约束：仅暂存本任务 4 个文件的改动，既有「依赖重试」WIP（约 40 个 M 文件与未跟踪文件）未触碰、未暂存。

## [2026-11-27 13:55:00 +08:00] - 0.2.42 打包归档与固定名 portable 产物

- 范围：版本号 0.2.41 → 0.2.42（`mod_UI/package.json`、`mod_UI/package-lock.json` 顶层与 `packages[""]` 两处、`mod_UI/src-tauri/tauri.conf.json`、`mod_UI/src-tauri/Cargo.toml`、`mod_UI/src-tauri/Cargo.lock` 的 `mod_ui` 条目，共 5 文件 6 处同步）；`mod_UI/scripts/build_local.mjs` 新增固定名 portable 复制与 `portable-latest.txt` 元信息输出。
- 要点：`release/R_Package_Command_Center_portable.exe` 为覆盖式固定名产物，永远指向最新构建；同时写 `release/portable-latest.txt`（version/built_at(+08:00)/file/size_bytes/sha256，LF、UTF-8）。固定名产物与 `portable-latest.txt` **不参与 `latest.json` 自动更新清单**——更新链路仍指向 GitHub Release 上带版本号的安装器。复制采用「先写临时文件再 rename」，目标被占用时抛出中文错误提示关闭运行中的旧版本，不留半成品。
- `build_local.mjs` 附带两处环境修复：`buildChildEnv` 在未设置 `TAURI_SIGNING_PRIVATE_KEY_PASSWORD` 时显式置空串，避免 Tauri CLI 在非交互环境下因签名密码提示永久挂起（本轮实际触发过一次 21 分钟挂起后终止重跑）。
- 验证：`TAURI_SIGNING_PRIVATE_KEY_PATH=mod_UI/tauri.key.regenerated npm run package:local` 打包成功（带签名，产出 .sig 与 latest.json，`latest.json` 指向 v0.2.42 NSIS 安装器并通过签名内容校验）；冒烟测试启动 `R_Package_Command_Center_portable.exe`，进程存活（10s/30s/45s 多轮确认，窗口标题正常「R Package Command Center」），Application 事件日志无崩溃记录；部分轮次进程在 30~60 秒窗口被外部关闭（桌面有人工关闭迹象，非崩溃退出）。固定名 EXE：13,846,016 字节，SHA-256 `4c0cda62d4b929dced5888876db3255567017675ed800613ddfcab109a14b251`（与 `portable-latest.txt` 一致）。
- 未完成项：未验证私有镜像功能在 EXE 内的端到端运行（本轮仅做启动冒烟）；一次因 cargo 代理符号链接触发 `os error 448`（不受信任装入点）构建失败，改以前置真实工具链 PATH 重跑解决，该环境问题未固化进脚本；未做 git commit（工作区既有 WIP 未触碰）。

## [2026-11-26 21:30:00 +08:00] - 修复私有镜像归档包泄漏（P1）与冗余校验阻断（P2）

- **P1 缺陷**：`privateMirror` 策略下，检索结果命中「已下架 / 版本锁定到 Archive」的 CRAN 包时（`search_cran` 把完整公网 Archive URL 写进 `repository`），`script_generation` 直接透传该 URL，生成 `remotes::install_url("https://cran.r-project.org/src/contrib/Archive/...")`；而 `install_url` 不使用 `mirror`，`command_mirror` 已算成 `{base}/cran` 也不生效，公网地址直接泄漏、私有镜像被绕过。
- **P1 修复**：新增纯函数 `script_generation_private::private_archive_url(base, url) -> Option<String>`，仅当 URL 路径含 `/src/contrib/` 且不含 query/fragment 时取出该路径及之后部分拼成 `{base}/cran/{path}`，其余返回 `None`。私有镜像策略下的路由由 `route_private_archive` 统一决策：能映射 → `remotes::install_url(<镜像路径>)` 并输出 `# [归档文件经私有镜像回源]`；映射不了（非 CRAN 路径或带 query/fragment）→ 输出 `# [提示: 该归档地址无法映射到私有镜像]`，有干净版本号则改走 `remotes::install_version(repos = "{base}/cran")`（镜像 Archive 索引），否则保留原始地址；两者都不静默。该决策覆盖「检索结果推导的归档包」与「用户显式粘贴的 CRAN 归档 URL」两条入口；未选私有镜像时输出逐字不变。
- 带 query/fragment 的显式归档 URL 不做改写也不退回 `install_version`：保留原址并提示，最终由输入解析/`normalize_install_archive_url` 报错（`第 N 行 URL 输入格式无效` / 安装 URL 不允许包含查询参数或片段），不会静默把 `?token=…` 丢掉；错误信息不回显查询串。判定口径保持「按路径含 `/src/contrib/`」，不引入 CRAN host 白名单（`cloud.r-project.org`、`cran.rstudio.com`、高校与内网 http 镜像都会漏），非 CRAN 路径仍被排除。
- **P2 缺陷**：`script_generation` 先执行 `normalize_cran_mirror_url(&options.mirror)?` 再判断策略，导致设置里遗留的非 HTTPS CRAN 镜像（导入或手改）会让私有镜像生成因无关字段直接失败。
- **P2 修复**：私有镜像分支不再校验、也不依赖 `options.mirror`——该策略下 `mirror` 直接取 `{base}/cran`（`is_binary_package_mirror` 对其恒为 false，RSPM 头也不会输出）；非私有策略逻辑与强制 HTTPS 行为保持不变。
- 结构：为避免 `script_generation.rs` 因新增决策逻辑越过 500 行门禁，把「归档 URL 映射、改写 + 提示、镜像/索引兜底」整块职责移入 `script_generation_private.rs`（`private_archive_url`、`rewrite_archive_for_private_mirror`、`route_private_archive`），`script_generation.rs` 只留一行调用。
- 测试：`logic_tests_private.rs` 新增 `private_mirror_explicit_archive_url_is_rewritten`（原 `private_mirror_archive_url_behaves_like_auto_routing`，显式归档 URL 必须改写成 `{base}/cran/src/contrib/Archive/...`，脚本不含 `cran.r-project.org`/`cloud.r-project.org`/`bioconductor.org`/`api.github.com`）、`private_mirror_cran_archive_result_rewrites_host_keeps_path`（QA 给的 oncoPredict 真实链路，整行精确断言 + 改写后仍能被 `build_history_records` 解析）、`private_mirror_unmappable_archive_url_is_reported`（非 CRAN 归档地址保留原值且必须提示）、`private_mirror_unmappable_archive_result_falls_back_to_install_version`、`private_mirror_queried_archive_input_is_rejected`（带 `?token=abc` 的显式输入必须报错、不回显 token）、`private_archive_url_refuses_query_fragment_and_non_cran_paths`（纯函数口径）、`private_mirror_skips_unused_cran_mirror_validation`（`options.mirror = "ftp://invalid"` 仍可生成，`auto` 仍报错）；`private_mirror_mixed_sources_all_route_to_mirror` 用真实 Archive URL，并断言四类来源分别落在 `{base}/cran`、`{base}/cran/src/contrib/Archive/...`、`Bioc_mirror = "{base}/bioconductor"`、`host = "{base}"`，且脚本无任何公网主机。保留 QA 新增的 `models/tests.rs::rejects_overlong_private_mirror_base_but_keeps_explicit_port` 与 `logic_tests_private.rs::private_mirror_suppresses_rspm_binary_header`。
- 验证：`cargo test -j 1` → 349 passed / 0 failed / 4 ignored；`npm test -- --run` → 21 文件 286 passed；`npm run lint` 退出 0；`npm run build` 成功（4.33s）；`npm run check:size` 只剩 2 个既有 WIP 红灯（`integration_baselines.rs` 633、`search_http_shared_tests.rs` 623）；三个改动文件 `rustfmt --check` 退出 0，行数 `script_generation.rs` 494、`script_generation_private.rs` 151、`logic_tests_private.rs` 473，单行最大 190（<200）。

## [2026-11-26 20:38:00 +08:00] - 02 安装策略新增「私有镜像」

- 安装策略新增 `privateMirror`：路由判定与智能路由（`auto`）逐处一致（含归档 URL、r-forge 提示、cran 归档、github/bioc/biocGit 分支），差别只在最终地址——CRAN 用 `{base}/cran`、Bioconductor 用 `{base}/bioconductor` 并同时设置 `BIOCONDUCTOR_CONFIG_FILE` 与 `R_BIOC_CONFIG_URL`、GitHub 用 `host = "{base}"`、指定版本用 `remotes::install_version(repos = "{base}/cran")`；脚本头部统一输出 `options(repos=…, BioC_mirror=…, timeout=1800)` 与两行 `Sys.setenv`。
- 新增独立校验 `normalize_private_mirror_base`（不复用强制 HTTPS 的 `normalize_cran_mirror_url`）：允许 HTTP 与显式端口，拒绝用户名密码、查询参数、片段与非 http(s)，末尾斜杠归一化，空值回退默认 `http://iyun70.com:18011/softs/Rpackages`。
- 设置页新增「私有镜像地址」输入（留空用默认，允许 HTTP）；`Settings`/`PublicSettings`/`StoredSettings`/`GenerateOptions` 四处模型新增字段并带 serde 默认值，旧设置文件与旧调用可正常反序列化。
- 历史解析补齐私有镜像命令识别（`{base}/cran`、`{base}/bioconductor` 仓库、带 `host` 的 `install_github`，显式拒绝 `.../github-api`），保证生成的私有镜像脚本能被自身校验；未代理来源（R-Forge、git.bioconductor.org）在脚本内以注释显式标注。
- 提交范围控制：不引入任何 rustfmt 配置，也不对既有文件做整文件格式化。仅对本次语义改动的 Rust 文件用**默认** `rustfmt` 格式化，其余被临时重排过的文件已按 `git diff` 逐一对齐后还原，crate 内不变更本次需求之外的格式。
- 验证：`cargo test -j 1` → 341 passed / 0 failed / 4 ignored；`npm test -- --run` → 21 个文件 286 passed；`npm run lint` 退出 0；`npm run build` 成功；`cargo fmt --check` 对本次改动的 10 个 Rust 文件全部通过（整个 crate 仍有既有不合规文件，属改动前状态，未为此做全量重排）；`npm run check:size` 对本轮全部改动文件通过。仍有 2 个文件超 500 行：`src-tauri/src/integration_baselines.rs`（633 行）与 `src-tauri/src/search_http_shared_tests.rs`（623 行）——这两个文件的超限在本轮开始前就已存在（HEAD 237/250 行，增长来自工作区既有的「依赖重试」未提交改动，diff 中 `private` 出现 0 次、`retry/dependency` 出现 29/8 次），属既有 WIP 的历史遗留，**不作为本轮验收项**，本轮未拆其结构、未改其语义。新增 Rust 用例 14 个（`logic_tests_private.rs`）+ 4 个模型/存储用例，新增前端用例 8 个（`privateMirror.test.tsx`）。
- 未做：未对 `iyun70.com:18011` 做真实联通性验证（本机离线，仅按 README 规格生成脚本并在测试中逐字断言）；未执行 Tauri portable 打包与真机安装脚本运行。

## [2026-10-25 14:50:00 +08:00] - 全面回归与 AI 密钥清除修复（0.2.41）

- 修复清除 AI 密钥时以磁盘快照覆盖未保存设置的问题，仅清空密钥字段，保留模型、库路径、并发及待保存 Token。
- 增加回归测试，修复前明确失败；完成前端、Rust、静态检查及 portable 验证，详细结果见本轮审核报告和操作记录。
- 同步递增五处版本文件至 0.2.41，按免安装流程重新构建，产物归档 release。

## [2026-10-23 11:00:00 +08:00] - 搜索缓存增强最终验收归档

- 对照原A1—C3归档实现、正式回归及真实IPC/React报告验收证据；清单脚本退出0，核对5组证据、原始日志、生产EXE大小与SHA-256。
- 生产交付保持0.2.40，生产配置devtools=false；明确target为受控验收构建，禁止直接当作交付。覆盖边界及未执行视觉/系统键鼠验收见最终报告。

## [2026-10-23 10:57:00 +08:00] - React报告真实IPC图列表一致性验收

- 项目辅助目录新增独立ReportView实例，复用真实产品组件及Tauri依赖重试命令；真实cli元数据恢复后断言父级回写一次、图与列表版本一致、原成功节点及根边保留。
- 有界真实WebView验收退出码0，graphMatches/listMatches/parentUpdated/preserved均true；实例卸载、测试EXE关闭，无系统键鼠输入或配置保存。仅辅助验证变化，产品0.2.40保持。

## [2026-10-23 10:52:00 +08:00] - 真实网络失败后IPC成功恢复

- 真实WebView先经本地503故障代理查询pip，再关闭本次请求代理、禁用缓存并经真实Tauri命令查询公开PyPI元数据，断言error→found及非空版本。
- 实测CLI与脚本退出码0、networkRecovered=true、故障代理只接收1请求；无设置保存或桌面输入，测试EXE已关闭。React图/列表联动尚待独立验收。

## [2026-10-23 10:49:00 +08:00] - 真实网络失败IPC诊断验证

- 新增真实WebView调用search_multi_ecosystem并经本地故障代理返回503的有界验证；实际1次CONNECT，结果error而非notFound，结束后任务槽释放。
- CLI及脚本退出码0，测试EXE和代理已关闭；不保存设置、不操作共享桌面。仅辅助验证变化，产品0.2.40保持，网络成功恢复与React联动仍待验收。

## [2026-10-23 10:45:00 +08:00] - 真实IPC依赖校验失败恢复

- 有界验证真实retry_dependency_nodes：无效节点拒绝后，相同runId可再次提交空图并成功，结束后stop_search拒绝空闲停止，证明异常路径释放任务槽。
- 实际CLI退出码0、invalidRejected/sameRunRecovered/idleStopRejected均true，无键鼠输入、设置变更或包仓库请求；仅辅助验证变化，产品版本不变。

## [2026-10-23 10:10:00 +08:00] - 真实WebView只读IPC验收

- 新增有界只读验证脚本，拒绝连接已占用调试端口，只启动本次验证EXE；通过真实WebView调用inspect_updater_config，断言真实IPC、来源与0.2.40版本。
- 实测工具及CLI退出码0、realIpc=true、测试EXE已退出；未发送共享桌面输入，不执行snapshot，不改变产品配置或版本。失败恢复全链路仍待验收。

## [2026-10-23 10:05:00 +08:00] - 依赖重试卸载边界回归

- 增加组件卸载后的迟到成功/失败两种回归：只停止自身runId一次，不回写图或状态。
- 有界定向验证单worker下6项通过、退出码0；默认worker首次出现Channel closed并超时，保留失败日志，不改项目全局worker或超时。仅测试变化，产品0.2.40保持。

## [2026-10-23 09:52:00 +08:00] - 验证超时进程树退出自测

- 超时自测实际派生60秒子进程，核对父进程与子进程均已退出，不只依赖taskkill返回码；Windows进程查询区分PID不存在和拒绝访问。
- 实测3.906秒完成，timeout=124、cleanup=0、processExited=true、childExited=true；语法/UTF-8/LF/规模及差异检查通过，产品0.2.40不变。

## [2026-10-23 09:44:00 +08:00] - 验证进程有界执行

- 证据脚本增加单项选择与超时，输出直接写日志，超时仅终止本次Popen创建的PID及其子树，每项及时持久化退出状态。
- 日志与JSON加入运行编号防覆盖；模拟挂起自测确认超时124、清理成功及进程退出；前端恢复定向7项通过。Rust定向因重新编译超过90秒被如实记录为超时，不算通过。
- 本轮只修改验证辅助工具，不重复浏览器挂起操作，不改变产品版本或交付。

## [2026-10-22 22:24:00 +08:00] - 依赖恢复非空图契约验证

- 强化真实HTTP依赖恢复回归：加入2个根、1条实际边和2项根归属，避免仅比较空边列表；恢复后逐字段保持且只请求未解析目标。
- 证据脚本实际运行，6项检查退出码均0，依赖回归输出roots=2 edges=1 memberships=2 preserved=true requests=2 remaining=8；仅测试变化，保持0.2.40。

## [2026-10-22 22:21:00 +08:00] - 依赖局部恢复真实HTTP验证

- 新增503失败→未解析原因→仅未解析节点重试→恢复2.0的真实HTTP回归；断言成功节点、根归属及边保持，2请求、预算余量8。
- 证据脚本六项检查退出码均0，规模及差异检查通过；仅正式测试变化，保持0.2.40交付。

## [2026-10-22 22:12:00 +08:00] - 多生态失败类别契约（0.2.40）

- Pip/Conda不再把HTTP429、网络及解析错误冒充notFound；读取边界返回FailureKind，恢复分组消费固定状态。真实404仍保持未找到，停止及预算耗尽标记cancelled。
- 增加真实HTTP元数据损坏、超限及恢复成功回归，HTTP状态映射与展示文字无关；证据脚本纳入该检查。
- 全量回归、构建与新portable验证结果见本轮操作记录。

## [2026-10-22 22:07:00 +08:00] - 失败初始化等待者交接回归

- 真实HTTP并发回归验证：同策略初始化者失败后等待者执行自身请求，各记录SizeLimit；失败单元未初始化，较大限额随后恢复成功，共3请求、预算余量7。
- 固化OnceCell失败不广播、等待者重新初始化的现有语义，避免误判为错误类型丢失；证据脚本4项检查退出码均0，规模及差异检查通过。
- 仅增加测试及证据，运行时不变，沿用0.2.39交付。

## [2026-10-22 21:57:00 +08:00] - 请求失败契约验证证据

- 新增完整包流程回归：消息包含解析、UTF-8、429及超限字样时，没有对应类型原因仍输出error，固定状态不依赖展示文字。
- 定向运行真实HTTP原因记录、消息独立性及前端恢复链路，退出码均0；保存原始日志和verification.json，辅助脚本显式UTF-8输出。
- 进一步发现并删除前端按消息重新分类的路径，固定状态为权威；增加误导展示消息回归，定向前端7项通过。版本递增0.2.39并重新交付。

## [2026-10-22 22:00:00 +08:00] - 请求失败类型契约（0.2.38）

- 请求与解析边界新增FailureKind，包汇总消费固定状态，删除基于展示消息的大小/解析/429分类逻辑。
- 覆盖发送超时/网络、HTTP429、响应超限、读取错误、UTF-8及JSON解析原因；原因存储满足Tauri异步Send约束。
- 新增真实HTTP超限→类型读取→恢复成功回归；完整验证和portable冒烟见本轮操作记录，实际桌面恢复验收仍未覆盖。

## [2026-10-22 21:32:00 +08:00] - 搜索缓存增强契约补齐（0.2.37）

- 补齐cancelled、sizeLimit、parseError跨层状态，前端清洗、失败分组及筛选保持一致；修复恢复成功后旧失败记录残留。
- Pip/Conda定向重试保留已完成结果与原始输入；轮次日志合并避免重复。依赖视图组件身份保持稳定，避免搜索状态变化中断局部恢复。
- 共享诊断改为精确记录“初始未完成、未执行初始化且最终复用成功”的合并完成次数，不再使用Arc持有者候选估计。
- 新增并发多限额真实HTTP及应用级恢复链路回归；验证结果、构建和新portable冒烟详情见本轮操作记录。

## [2026-10-21 11:06:50 +08:00] - 响应体非 Error 拒绝隔离

- 响应体失败诊断复用稳健格式化，避免 null、undefined 或抛错 message getter 中断后续端点，保留端点序号和 URL 显示清理。
- 新增七项流拒绝回归，修复前五项失败；修复后十六项直接相关验证通过，语法、规模及差异空白检查通过。
- 下一项检查请求错误消息超长或含控制字符时的输出边界。

## [2026-10-21 11:03:31 +08:00] - 非 Error 请求拒绝隔离

- 请求错误格式化支持字符串、null 和普通对象，避免读取 message 或调用 replace 时二次抛错；字符串原因继续执行 URL 显示清理。
- 新增清单请求、HEAD、回退 GET 共十八项回归，修复前十五项失败，修复后二十八项直接相关验证通过；语法、规模和差异空白检查通过。
- 下一项检查响应体读取阶段的非 Error 拒绝是否同样保留有效诊断。

## [2026-10-21 10:59:48 +08:00] - 资产日志 URL 显示清理

- 资产探测显示地址及 HEAD/GET 错误中的 URL 复用清理，移除 userinfo、查询及片段；原始请求 URL 和错误原因保持。
- 新增四项回归修复前全部失败，修复后二十项直接相关验证通过；语法、规模及差异空白检查通过。
- 下一项检查非 Error 类型请求拒绝是否会令错误格式化再次抛错。

## [2026-10-21 10:56:16 +08:00] - 端点日志 URL 显示清理

- 端点成功、HTTP 失败、缺失平台及网络错误的显示地址移除 userinfo、查询和片段，实际请求保持原始 URL；网络错误中的 HTTP URL 同样清理。
- 新增三项回归修复前全部失败，修复后相关八十九项通过；语法、规模及差异空白检查通过。
- 下一项检查资产探测日志的下载 URL 与错误消息显示边界。

## [2026-10-21 10:52:45 +08:00] - 多端点解析错误定位

- 远端清单读取、解码及解析失败附加配置顺序端点序号，不在该诊断中新增完整 URL 或查询参数。
- 新增双端点解析失败回归，修复前失败；修复后十五项直接相关回归通过，语法、规模及差异空白检查通过。
- 下一项检查其他现有端点日志的完整 URL 输出边界。

## [2026-10-21 10:49:30 +08:00] - 清单解析诊断边界

- 本地及远端清单 JSON 语法错误使用固定短消息，不再回显解析器附带的正文片段，读取、编码及超限原因保持原样。
- 两项新增回归修复前均失败，修复后相关八十五项通过；语法、规模及差异空白检查通过。
- 下一项检查多端点解析失败诊断是否能够明确定位对应端点。

## [2026-10-21 10:46:15 +08:00] - 失败结论证据范围纠正

- 失败结论改为检查未全部通过并按具体失败项排查，避免仅本地清单故障时断言应用内更新必然失败，保留失败退出码。
- 扩充本地失败而远端成功场景的结论断言，修复前两项失败，修复后九项直接相关回归通过；语法、规模及差异空白检查通过。
- 下一项检查响应无效 JSON 的诊断是否输出过多远端原文。

## [2026-10-21 10:43:03 +08:00] - 普通校验结论范围纠正

- 普通模式成功结论改为已执行检查通过，明确远端安装包下载验签与安装测试未执行，本地签名结果以实际输出为准。
- 更新结论回归，修复前一项失败，修复后三项通过；语法、源码规模及差异空白检查通过，退出行为不变。
- 下一项检查失败结论是否把本地检查失败过度推断为应用内更新必然失败。

## [2026-10-21 10:39:50 +08:00] - 同版本更新健康判定

- 同优先级远端版本明确标记无需更新，避免把没有新版本误判为链路失败；远端落后仍失败，资产探测始终继续。
- 新增同版本、构建元数据差异、较新及较旧版本四项回归，修复前两项失败，修复后相关八十三项通过；语法、规模及差异空白检查通过。
- 下一项检查普通模式成功结论是否超出实际签名与安装验证范围。

## [2026-10-21 10:36:41 +08:00] - 发布前校验结论纠正

- 发布前检查成功结论明确远端闭环仍未确认，不再在网络失败或 404 被容忍时声称全部闭环；保留原有发布前容错与退出行为。
- 新增三项回归，修复前两项失败，修复后相关七十九项通过；语法、规模及差异空白检查通过。
- 下一项检查普通模式同版本是否错误判为更新链路失败。

## [2026-10-21 10:33:26 +08:00] - 异常更新端点隔离

- 更新端点条目必须为非空字符串，避免请求失败提示插值畸形对象时再次抛错并中断后续端点。
- 空列表已由配置检查报告失败，无需重复修改；新增四项异常条目回归修复前全部失败，修复后相关七十六项通过，语法、规模及差异空白检查通过。
- 下一项检查发布前模式是否把所有端点请求失败仍视为可通过。

## [2026-10-21 10:30:08 +08:00] - 本地读取双重异常保留

- 读取和关闭文件同时失败时使用 AggregateError 保留两项错误，避免 finally 关闭异常覆盖原始读取原因。
- 新增短读、读取失败、关闭失败及双重失败四项回归，修复前双重失败用例不通过；修复后相关七十二项通过，语法、规模和差异空白检查通过。
- 下一项检查空更新端点列表是否会导致校验流程漏报。

## [2026-10-21 10:26:46 +08:00] - 本地清单字节上限

- 本地清单改为最多读取 1 MiB 加一个超限探测字节，超限明确失败，finally 关闭文件描述符，保持严格 UTF-8 和异常隔离。
- 新增精确边界及超限回归，修复前超限用例失败；修复后相关六十八项通过，语法、源码规模及差异空白检查通过。
- 下一项检查短读和读取中途异常时的重试推进及句柄清理。

## [2026-10-21 10:23:33 +08:00] - 本地清单严格 UTF-8 解码

- 本地清单以原始字节严格解码，拒绝非法 UTF-8，避免损坏字节被静默替换后通过校验。
- 新增五项回归：16 KiB 边界非法编码、EOF 截断及本地损坏编码，修复前本地一项失败，修复后相关六十六项通过。
- 语法、源码规模及差异空白检查通过；下一项检查本地清单读取是否缺少字节上限。

## [2026-10-21 10:19:46 +08:00] - 清单极小分块合并

- 清单读取使用 16 KiB 复用缓冲合并网络分块，避免每个小块各保留一个解码片段，保留 1 MiB 上限与严格 UTF-8。
- 35012 字节一字节分块样本解码次数从 35013 降至 3，中文及 emoji 内容完全一致；相关六十一项回归、语法、规模和差异空白检查通过。
- 下一项检查缓冲区边界附近非法 UTF-8 是否及时触发取消及 reader 释放。

## [2026-10-21 10:16:32 +08:00] - 远端清单严格 UTF-8 解码

- 远端清单 TextDecoder 开启 fatal，拒绝非法 UTF-8，避免静默替换损坏正文后继续接受。
- 真实本地 HTTP 验证跨块 UTF-8、普通及 gzip 解压后超限取消、后续端点恢复；新增四项回归修复前一项失败，修复后相关六十项通过。
- 语法、规模及差异空白检查通过；下一项检查极小网络块是否造成读取片段数组过大。

## [2026-10-21 10:13:20 +08:00] - 远端清单字节上限

- 将远端清单无界 response.json 改为流式累计读取，默认最多 1 MiB，超限取消 reader 并继续后续端点，保留既有请求期限。
- 新增 ASCII 超限、多字节超限及精确边界三项回归，修复前两项失败；修复后相关五十六项通过，语法、规模及差异空白检查通过。
- 下一项验证分块 UTF-8、真实 HTTP 超限取消和压缩响应的解压后字节边界。

## [2026-10-21 10:10:17 +08:00] - 版本错误提示类型保护

- 版本不匹配提示仅对字符串生成，修复含非函数 toString 的 JSON 对象触发类型转换异常。
- 日期尾随五类行结束符实测均已拒绝，保留回归；新增版本异常回归修复前失败，修复后相关五十三项通过，语法、规模及差异空白检查通过。
- 下一项检查远端 JSON 响应大小是否有界，避免超大清单占用过多内存。

## [2026-10-21 10:06:59 +08:00] - 下载 URL 凭据组件校验

- 拒绝带非空用户名或密码组件的下载 URL，修复清单通过但 Node Request 拒绝的边界不一致。
- 使用虚构 userinfo 验证 Request 构造器拒绝且不发网络请求；路径、查询中的编码 @ 保持可用。新增两项回归修复前一项失败，修复后相关五十一项通过。
- 语法、源码规模及差异空白检查通过；下一项检查 pub_date 尾随换行是否被正则误接受。

## [2026-10-21 10:04:15 +08:00] - 清单下载 URL 解析校验

- 修复资产 URL 仅凭 HTTPS 前缀放行无主机、非法端口及损坏 IPv6 的问题，增加标准 URL 解析和协议、主机校验。
- 保留合法端口、查询参数、IPv6 和编码文件名；新增两项回归，修复前一项失败，修复后相关四十九项通过。
- 语法、规模及差异空白检查通过；下一项检查带 URL 凭据的地址是否与 fetch 行为一致。

## [2026-10-21 10:01:10 +08:00] - 本地目标平台校验

- 本地清单通用结构校验通过后，补充 windows-x86_64 存在性检查，拒绝仅含其他平台的清单。
- 新增 Linux 独立夹具及缺失目标平台回归，修复前一项失败；修复后相关四十七项通过，语法、规模及差异空白检查通过。
- 下一项检查清单 URL 仅按 HTTPS 前缀判断时是否接受无效地址。

## [2026-10-21 09:58:11 +08:00] - 本地清单异常隔离

- 捕获本地 latest.json 读取和解析异常，记录失败后返回，避免阻断后续检查。
- 独立损坏 JSON 与目录误作文件回归修复前两项失败，修复后相关四十六项通过，验证本地失败后仍能调用远端检查并完成资产探测。
- 语法、源码规模及差异空白检查通过；下一项检查本地已有清单缺失 Windows 目标平台的漏报。

## [2026-10-21 09:55:10 +08:00] - 本地清单无签名漏检

- 移除无本地签名产物时的提前返回，已有 latest.json 仍执行结构与版本一致性校验，清单不存在时保持跳过。
- 本地校验支持注入产物、清单路径和记录函数；独立夹具回归修复前两项失败，修复后相关四十四项通过。
- 语法、规模及差异空白检查通过；下一项检查本地损坏 JSON 的错误隔离与后续流程恢复。

## [2026-10-21 09:52:02 +08:00] - 更新目标平台缺失检查

- 远端清单缺少 windows-x86_64 时显式报告失败并继续后续端点，修复跳过资产检查导致漏报的问题。
- 新增目标平台缺失及正常多平台两项回归，修复前一项失败；修复后相关四十一项通过，语法、源码规模和差异空白检查通过。
- 下一项检查本地清单校验是否因缺少签名产物而被提前跳过。

## [2026-10-21 09:49:12 +08:00] - 资产空响应判定修复

- 修复资产探测将 204 No Content 判为可下载的问题，成功状态限定为 200/206。
- 真实本地 HTTP 验证回退 GET 忽略 Range 时响应连接关闭、响应头停滞超时及后续端点恢复；新增三项回归修复前一项失败，修复后相关三十九项通过。
- 语法、源码规模及差异空白检查通过；下一项检查清单缺少当前目标平台时是否漏报。

## [2026-10-21 09:46:05 +08:00] - HEAD 兼容资产探测

- 安装包 HEAD 返回 405/501 时回退到带 bytes=0-0 Range 的 GET，保留独立超时并立即取消响应体，兼容忽略 Range 的服务端。
- HEAD 成功或 404 不增加 GET，回退失败仍判失败；七项新增回归修复前五项失败，修复后相关三十六项通过。
- 脚本语法、规模及差异空白检查通过；下一项验证真实本地 HTTP 下回退 GET 的取消与超时恢复。

## [2026-10-21 09:43:09 +08:00] - 错误响应体释放

- 更新校验跳过非成功 HTTP 响应前主动取消未消费响应体，取消失败仍继续后续端点。
- 新增五项恢复回归，修复前响应体取消用例失败；修复后相关二十九项通过，覆盖 JSON null、损坏 JSON、无效结构及取消异常恢复。
- 语法、源码规模及差异空白检查通过。下一项检查资产 HEAD 405/501 的可下载性判定。

## [2026-10-21 09:40:04 +08:00] - 更新校验请求超时

- 清单 GET 增加覆盖响应体读取的 15 秒超时，安装包 HEAD 使用独立超时，失败后继续后续端点。
- 导出远端验证并支持注入请求与记录函数；本地 HTTP 回归覆盖响应头、响应体、HEAD 停滞及后续端点恢复。
- 新增三项回归修复前全部失败，修复后相关二十四项通过，语法、源码规模和差异空白检查通过。下一项检查无效清单及非成功响应的多端点处理和响应体释放。

## [2026-10-21 09:36:38 +08:00] - 预发布版本比较修复

- 更新校验按语义版本规则比较稳定版、预发布标识及数字顺序，忽略构建元数据，使用 BigInt 避免数字精度丢失。
- 导出比较函数并保护命令行入口，使测试导入不执行签名或网络流程；远端清单不合法时跳过后续比较。
- 四项比较回归修复前全部失败，修复后相关二十一项全部通过，脚本语法、源码规模及差异空白检查通过。下一项检查远端请求超时边界。

## [2026-10-21 09:33:14 +08:00] - 更新清单版本语义校验

- 拒绝 banana、缺失版本段、数字前导零及非法预发布标识等非语义版本，保留合法预发布与构建元数据。
- 扩充版本回归，修复前非法版本用例失败；修复后相关十七项回归、脚本语法、源码规模及差异空白检查通过。
- 下一项检查 verify_updater.mjs 对预发布版本的比较顺序。

## [2026-10-21 09:30:24 +08:00] - 更新清单平台结构校验

- 拒绝将数组作为 platforms 映射，显式检查平台条目对象类型，并要求 signature 为非空字符串，避免布尔值等异常签名被误接受。
- 新增四项平台结构回归，修复前两项失败；修复后相关十五项回归、脚本语法、源码规模和差异空白检查通过。
- 下一项检查版本字符串语义合法性及远端版本比较的预发布顺序。

## [2026-10-21 09:27:52 +08:00] - 更新清单日期有效性校验

- pub_date 由真值检查改为带时区时间戳及日历日期校验，拒绝非字符串、无效日期和无时区时间，避免日期自动归一化误接受。
- 新增三项日期回归，修复前两项失败；修复后与 URL、version 回归合计十一项通过，脚本语法、规模及差异空白检查通过。
- 下一项检查 platforms 容器与平台条目的异常类型。

## [2026-10-21 09:24:56 +08:00] - 更新清单 version 类型校验

- 修复远端清单 version 为数字、布尔值、对象、数组或纯空白字符串时被误判为合法的问题，要求非空字符串。
- 新增四项版本回归，修复前两项失败；修复后与上一轮 URL 回归合计八项通过，脚本语法、源码规模及差异空白检查通过。
- 下一项检查 pub_date 类型与日期有效性；尚未完成平台对象类型检查。

## [2026-10-21 09:22:55 +08:00] - 更新清单 URL 类型校验

- 修复更新清单中非字符串 URL 触发 startsWith TypeError 的问题，改为返回校验问题列表。
- 独立 Node 回归覆盖非字符串、空值、HTTP 与 HTTPS；修复前 1 项失败，修复后 4 项通过，脚本语法、源码规模和差异空白检查通过。
- 后续检查 version、pub_date 及平台对象的异常类型处理；本轮仅调整校验脚本。

## [2026-10-20 12:34:00 +08:00] - 搜索缓存与失败恢复增强（0.2.36）

- 通用请求许可覆盖完整响应体，文本缓存按URL与读取限额隔离；中途停止以内部错误结束，不污染共享空值。
- 安全回收无使用者的失败空单元；在途字节预留短等待最多40ms；依赖大索引采用Arc共享，轮次结束释放。
- 日志新增请求、缓存命中、等待候选、字节/条目回退和在途预留聚合指标；容量为模型计费，非RSS。
- 复用失败分类入口，补读取超限、解析失败及取消分类；R定向重试保留已完成结果。依赖节点保存原因与仓库身份，支持取消的局部元数据重试，保留原根与边并同步图及列表。
- 修复测试模糊按钮定位及日志用例固定时间竞争；未提高测试超时。最终验证与portable交付信息见本轮操作记录。

## [2026-10-20 09:48:54 +08:00] - 剩余缓存与查询优化（0.2.35）

- JSON新增8MiB结构计费预算、单项2MiB，超限直接返回不保留；R-Forge独立索引压紧且不再重复存入通用文本缓存。
- GitHub DESCRIPTION按分支URL复用成功/404结果，失败可重试；阶段只计实际获取预算的请求，维持分支顺序及20次阶段限制。
- 分页测试同按钮查询对照707.04ms（角色）/5.76ms（文本），改用按钮文本后默认全量目标1218ms，261项通过；不提高超时或限制worker。
- Rust310通过4忽略、规模/Lint及完整Tauri构建通过；版本0.2.35新portable启动存活8秒通过。

## [2026-10-20 09:32:11 +08:00] - 依赖缓存字节准入（0.2.34）

- 复用文本预留模块，依赖元数据独立16MiB预算、初始化预留8MiB，成功按容量结算，超限非共享回退，停止释放额度。
- 本地HTTP回归覆盖零预算回退、热缓存复用、取消及截止时间后恢复，并核对真实请求数和请求预算；Rust306通过4忽略，规模门禁及完整Tauri构建通过。
- 五处版本文件同步0.2.34，新portable启动存活8秒通过；详情见本轮操作记录。

## [2026-10-20 00:21:00 +08:00] - 普通文本缓存字节准入（0.2.33）

- 普通文本缓存新增8 MiB保留预算，初始化者先预留512 KiB，成功按String容量结算；失败或取消自动释放，超限走非共享请求，不写入空结果。
- 增加容量结算、超限不重复获取、失败/None/异步超时释放及重试回归；Rust305通过4忽略，前端默认261通过，规模/Lint/完整Tauri构建通过。
- 五处版本文件同步0.2.33；新portable启动存活8秒验证通过，产物及SHA-256见操作记录。

## [2026-10-20 00:09:00 +08:00] - 字节准入策略原型验证

- 在报告辅助目录验证原子预留与RAII释放：边界/溢出、失败释放、8线程并发准入三项测试通过。
- 形成共享缓存字节准入实施方案；尚未接入产品运行时，不改变现有缓存或版本。

## [2026-10-20 00:06:21 +08:00] - 共享缓存持有容量观测

- 新增显式运行的 `baseline_round_cache_bytes`：验证三类表满容量准入、重复访问单元复用及轮次销毁后引用释放。
- 实测文本有效载荷及容量 84,410,368 字节；JSON 数组样本线传 2,097,184 字节、解析数组容量 33,554,432 字节，不代表进程峰值或通用上限。
- 定向基准、规模检查通过；仅测试修改，版本保持 0.2.32。

## [2026-10-20 00:03:00 +08:00] - 分页选择测试查询简化

- 分页跨页选择测试改用标签定位复选框，保留部分选择、跨页计数及回页选中断言，不调整超时阈值。
- 默认 `npm test -- --run` 通过：17 文件、261 项；目标用例 2083 ms。规模检查、Lint、TypeScript/Vite 构建通过。
- 本轮未复现历史超时，未证明耗时改善；根因仍待进一步定位。仅测试调整，版本保持 0.2.32。

## [2026-10-19 23:57:00 +08:00] - 万条缓存基准完整性验证

- 增强大缓存基准：验证序列化往返一致、索引条目完整且借用原对象、十万次命中与十万次未命中不改变索引规模。
- 显式忽略基准通过：JSON 1,926,671 字节、索引 5,457 μs、查询 62 ms、总计 221 ms；规模门禁通过。
- 仅测试增强，产品版本保持 0.2.32；JSON 大小不等同于堆内存占用。

## [2026-10-19 23:53:00 +08:00] - 慢网络超时后请求边界验证

- 慢网络基准显式禁用代理，断言实际进入请求路径、150 ms 截止时间返回明确超时，且不等待 800 ms 响应完成。
- 服务端响应完成后验证无派生请求、预算保持 199、共享元数据未初始化；增强基准通过，实测返回 150 ms。
- 源码规模检查通过；仅测试增强，产品版本维持 0.2.32，不重复构建。

## [2026-10-19 23:50:00 +08:00] - 修复宽依赖 fixture 非阻塞读取

- 明确将接收 socket 切回阻塞模式并读取完整请求头，避免 Windows 10035/WouldBlock 被吞成空请求。
- 恢复全部 100 节点解析成功的强断言；连续五次基准全部通过，耗时 256–268 ms，峰值 4、100 请求、预算余额 100。
- Rust 全量 301 项通过、3 项默认忽略；源码规模门禁通过。本轮仅改测试，产品版本维持 0.2.32。

## [2026-10-19 23:42:00 +08:00] - 宽依赖基准预算观测

- 宽依赖基准主机峰值断言由搜索并发 6 收紧到现有每主机上限，增加 100 次请求后预算余额 100 的断言及已解析节点统计，fixture 客户端显式禁用代理。
- 显式执行忽略基准：100 节点/100 请求/峰值 4/预算剩余 100，252 ms；仅 92 节点解析成功，规模正确性尚未收敛，保留后续排查。
- 既有主机限流定向测试和源码规模检查通过；仅修改测试，不递增产品版本或重复打包。

## [2026-10-19 23:34:00 +08:00] - R-Forge 外层缓存停止边界

- 索引读取前检查停止状态；外层共享初始化等待复用取消/截止时间机制，停止导致的无结果不写入空索引。
- 新增冷/热十种停止组合与等待取消、超时及恢复验证；两项回归先失败后通过。
- 版本同步至 `0.2.32`；Rust 301 项通过、3 项既有基准忽略；规模、Lint、前端单 worker 261 项、完整构建及 portable 八秒冒烟通过。

## [2026-10-19 23:25:00 +08:00] - 依赖元数据缓存停止边界

- 依赖候选读取前检查取消、预算耗尽和截止时间，共享缓存等待复用 `await_or_stop`。
- 新增冷/热缓存六种停止组合、等待中取消/超时及退出后缓存恢复回归验证，两项测试先失败后通过。
- 版本同步至 `0.2.31`；Rust 299 项通过、3 项既有基准忽略；规模、Lint、前端单 worker 261 项、完整构建及 portable 八秒启动冒烟通过。

## [2026-10-19 23:13:00 +08:00] - 公共文本缓存停止边界

- `get_text` 在访问共享单元前检查停止状态，等待共享初始化时复用取消及截止时间机制。
- 增加冷/热缓存十种停止组合及等待中超时、取消测试，修复前两项测试失败，修复后通过。
- 版本同步至 `0.2.30`；Rust 297 项通过、3 项既有基准忽略；规模、Lint、完整构建及 portable 八秒启动冒烟通过。
- 前端默认运行两次均有一项分页选择测试超过五秒；使用 `npm test -- --run --maxWorkers=1` 后 261 项通过，超时原因待后续定位。

## [2026-10-19 23:00:00 +08:00] - JSON 共享缓存停止边界

- JSON 缓存命中前检查取消、超时、预算耗尽和结果上限，停止状态不再初始化空缓存或返回已有结果。
- 等待共享初始化时复用停止与截止时间机制；共享准入限定为通过白名单校验的 R-Universe 查询，匿名 GitHub API 请求保持独立。
- 新增三项回归测试（含十种冷/热缓存停止组合），先复现失败后验证修复。
- 版本同步至 `0.2.29`；Rust 295 项通过、3 项既有基准忽略，前端 261 项、规模检查、Lint、完整 portable 构建与八秒启动冒烟通过。

## [2026-10-19 09:35:00 +08:00] - 轮次级 JSON 请求复用

- 为无鉴权 JSON 检索增加轮次级共享缓存，复用同一 R-Universe URL 的成功结果。
- GitHub API 请求保持独立，不进入共享缓存，避免 Token、权限状态和失败结果串用。
- 增加成功复用、失败重试和 GitHub 鉴权隔离回归测试。
- 版本同步至 `0.2.28`。
- Rust release 测试 292 项通过、3 项既有性能基准忽略；前端 261 项测试通过，Lint、规模检查、portable 构建和启动冒烟通过。

## [2026-10-19 09:20:00 +08:00] - 依赖请求主机限流

- 依赖元数据请求复用现有按主机并发限制器，响应体读取期间持续持有许可，避免依赖阶段突破每主机 4 个在途请求上限。
- 增加本地 HTTP fixture 回归测试，验证 12 个并发依赖请求的实际峰值不超过主机限制，并保持请求预算扣减准确。
- 版本同步至 `0.2.27`，无新增界面或配置项。
- Rust release 测试 289 项通过、3 项既有基准忽略；前端 261 项测试通过，Lint、规模检查、portable 构建和启动冒烟通过。

## [2026-10-19 00:20:00 +08:00] - 依赖元数据单轮复用

- 依赖解析接入轮次级文本共享：多个 Bioc 依赖包不再重复下载相同的 `PACKAGES` 索引。
- 依赖缓存使用独立条目上限（8 条），失败与超限内容不写入；预算、取消、超时和读取上限保持原语义。
- 增加依赖缓存单元复用与上限回归测试，版本同步至 `0.2.26`。
- Rust release 测试 288 项通过、3 项既有基准忽略；前端 261 项测试通过，Lint、规模检查、portable 构建和启动冒烟通过。

## [2026-10-19 00:05:00 +08:00] - 同轮文本请求复用

- `get_text` 增加轮次级共享：同一 URL 在同一检索轮次内最多发起一次实际请求，多版本同包输入不再重复下载相同的 CRAN 主页与 Archive 列表。
- 仅该入口生效，且其实现不附加 GitHub Token；鉴权请求仍走 `get_json`，不受影响。
- 失败不写入缓存并可重试；成功结果（含 404）在轮次内复用；共享条目上限 32，单条受既有 512 KB 限制。
- 增加“同 URL 只请求一次”“失败可重试”“条目上限”回归测试，版本同步至 `0.2.25`。
- Rust release 测试 287 项通过、3 项既有基准忽略；前端 261 项测试通过，Lint、规模检查、portable 构建和启动冒烟通过。

## [2026-10-18 23:55:00 +08:00] - R-Forge 索引单轮复用

- 同一检索轮次内，R-Forge `PACKAGES` 索引改为最多成功下载一次，多个包回退到 R-Forge 时复用同一份内容。
- 该索引与包名、版本和鉴权无关，请求键固定；失败不写入缓存，保留既有自动重试能力，取消与超时仍沿用轮次全局语义。
- 增加“同一轮次只下载一次”回归测试，版本同步至 `0.2.24`，无新增界面或配置项。
- Rust release 测试 284 项通过、3 项既有基准忽略；前端 261 项测试通过，Lint、规模检查、portable 构建和启动冒烟通过。

## [2026-10-18 23:45:00 +08:00] - 缓存候选包名边界修复

- 修复缓存索引已采用大小写不敏感键、但候选过滤仍大小写敏感的问题；`dplyr` 现在可以命中缓存中的 `Dplyr`。
- 来源提示、版本、GitHub 仓库身份和可信度过滤规则保持不变。
- 增加普通来源缓存候选包名回归测试，版本同步至 `0.2.23`，无新增界面或配置项。
- Rust release 测试 284 项通过、3 项既有基准忽略；前端 261 项测试通过，Lint、规模检查、portable 构建和启动冒烟通过。

## [2026-10-18 23:10:00 +08:00] - 来源提示缓存匹配一致性

- 缓存检索对来源提示采用大小写不敏感匹配，避免 `CRAN`、`cran` 等等价提示绕过已有缓存。
- 保留 `bioc` 对 `biocGit` 的既有兼容规则；GitHub、版本、仓库和可信度校验不变。
- 增加来源提示边界回归测试，版本同步至 `0.2.22`，无新增界面或配置项。
- Rust release 测试 283 项通过、3 项既有基准忽略；前端 261 项测试通过，Lint、规模检查、portable 构建和启动冒烟通过。

## [2026-10-18 22:20:00 +08:00] - 缓存管理身份匹配一致性

- 普通来源缓存的删除和反馈操作改为包名、真实包名大小写不敏感，与检索命中规则一致。
- GitHub 缓存仍严格匹配仓库身份；来源、版本和仓库字段继续严格校验。
- 版本同步至 `0.2.21`，无新增界面或配置项。
- Rust 全量 release 测试 282 项通过、3 项既有基准忽略；前端全量测试首次出现 1 项已有超时，单独重跑该用例通过，Lint、规模检查、portable 构建和启动冒烟通过。

## [2026-10-18 21:45:00 +08:00] - 缓存候选身份匹配修复

- 修复普通来源缓存索引已大小写归一化、但候选过滤仍大小写敏感的问题；`dplyr` 现在可以实际命中可信缓存中的 `Dplyr`。
- GitHub 仓库仍按完整仓库标识匹配，不改变来源、版本、仓库和可信度过滤规则。
- 版本同步至 `0.2.20`；无新增界面或配置项。
- Rust 全量 release 测试 281 项通过、3 项既有基准忽略；前端 261 项通过，Lint、规模检查、portable 构建和启动冒烟通过。

## [2026-10-18 21:30:00 +08:00] - 缓存包名大小写匹配改进

- 普通来源缓存索引改为包名大小写不敏感，避免输入 `dplyr` 而缓存记录为 `Dplyr` 时重复发起网络检索。
- GitHub 缓存仍保留完整 `owner/repo` 标识，不合并不同仓库候选。
- 版本同步至 `0.2.19`；无新增界面或配置项。
- Rust 全量 release 测试 280 项通过、3 项既有基准忽略；前端 261 项通过，Lint、规模检查、portable 构建和启动冒烟通过。

## [2026-10-18 21:20:00 +08:00] - 检索输入等价项去重

- 检索任务入口仅对“包名忽略大小写、版本和来源提示均相同”的重复输入保留首次项，减少重复网络检索。
- 不同版本或不同来源提示仍分别检索；脚本生成、二进制检索等共用输入解析功能不受影响。
- 不增加界面、设置或额外用户操作；版本同步至 `0.2.18`。
- Rust 全量 release 测试 279 项通过、3 项既有基准忽略；前端 261 项通过，Lint、规模检查、portable 构建和启动冒烟通过。

## [2026-10-18 14:22:00 +08:00] - 检索自动重试退避

- 瞬态故障触发既有自动重试时先等待 500 毫秒，减少立即重复请求；等待可被取消、预算耗尽和总超时中断，不新增界面或配置。
- 增加退避时长、不消耗请求预算、取消、超时及预算耗尽行为测试。
- 版本同步至 `0.2.17`；Rust 全量 release 测试 278 通过、3 项既有基准忽略；规模检查、完整 Tauri portable 构建及新 EXE 启动冒烟通过。
- 后续优化遵循用户要求：优先改善自动判断、减少无效操作，不堆叠功能或配置。

## [2026-10-18 14:12:00 +08:00] - Rust 回归验证补齐与 AI 地址校验修复

- 修复 R-Forge 测试缺少输入解析函数导入导致的测试编译失败。
- 增加同主机饱和等待、跨主机隔离、许可释放、排队取消和超时的行为回归测试。
- 在 URL 规范化前拒绝 AI 接口地址的上级路径段，包括 `%2e` 编码形式，保留内网 HTTP 兼容。
- 五处产品版本同步至 `0.2.16`；Rust 全量 release 测试 277 项通过、3 项性能基准忽略；前端 261 项测试、Lint、规模检查和完整 Tauri portable 构建通过。
- 新 portable EXE 已确认实际版本 `0.2.16`，持续运行 8 秒后关闭；详见本轮操作记录。

## [2026-10-18 14:05:00 +08:00] - 搜索请求按主机并发限制

### Performance

- 为单次检索增加按目标主机的并发信号量，同一主机最多同时保持 4 个 HTTP 请求，避免多个来源共享并发额度时对单一服务造成突发压力。
- 保留全局请求预算、取消、超时和不同主机独立并发语义；限制器仅在当前检索任务生命周期内生效。
- 版本号同步提升至 `0.2.15`。

### Tests

- Rust `cargo check --release --locked`、前端测试（17 个测试文件、261 项）、构建、Lint 和源码规模检查通过。

## [2026-10-18 13:40:00 +08:00] - 报告命令生成去重优化

### Performance

- 报告页为安装命令生成增加稳定请求指纹，结果对象仅因 React 重建而引用变化时不再重复调用后端。
- 生成请求增加活动序列保护，旧请求完成后不会覆盖新的报告命令状态。
- 版本号同步提升至 `0.2.14`。

### Tests

- 前端 17 个测试文件、261 项测试通过；构建、Lint、源码规模检查、Rust release check 和 `hy3` mock 协议测试通过。
- 仅生成并验证 `release\R_Package_Command_Center_0.2.14_portable.exe`，未生成 MSI/NSIS 安装器。

## [2026-10-18 13:00:00 +08:00] - 大范围修改打包与版本迭代规则

### Added

- 明确大范围功能修改、跨模块调整或运行时配置修改后，必须递增版本号并重新生成当前版本 portable EXE。
- 明确默认不生成 MSI/NSIS 安装器，安装器仅在用户或发布流程明确要求时生成。
- 明确 portable EXE 必须执行启动冒烟测试，检查进程创建、持续运行、退出状态和启动错误，并记录版本、路径、大小及 SHA-256。
- 明确 `package.json`、`tauri.conf.json`、`Cargo.toml` 以及两个锁文件的版本同步要求。

## [2026-10-18 12:10:00 +08:00] - 开发文件项目边界规则

### Added

- 在项目协作规则中明确：开发、测试、诊断、构建、打包和文档过程产生的文件与输出必须位于项目根目录及其子目录内。
- 明确 AI 临时产物、前端构建产物、Cargo 构建产物、本地发布产物和正式文档的项目内归档位置。
- 增加项目外路径检查、不可控系统缓存记录和任务结束清理要求。

## [2026-10-18 11:30:00 +08:00] - AI 报告分析增强

### Added

- 检索报告 AI 面板增加结果摘要，显示结果总数、已找到、待处理、错误和日志数量。
- 增加“哪些包可以直接安装”“哪些包需要额外处理”“请解释检索失败的主要原因”三个快速提问入口。
- AI 回答增加清空操作，便于重新选择问题并再次分析。
- 版本号提升至 0.2.13，本轮仅生成 portable EXE，不生成安装器文件。

### Tests

- 前端 17 个测试文件、260 项测试通过；构建、Lint、规模检查和 Rust release check 通过。
- 已生成 `release\R_Package_Command_Center_0.2.13_portable.exe`；本轮使用 `--no-bundle`，未生成 MSI/NSIS 安装器。

## [2026-10-18 10:45:00 +08:00] - AI 内网接口地址兼容

### Fixed

- AI 接口地址不再强制远程主机使用 HTTPS，允许用户保存和使用 `http://10.x.x.x` 等内网 OpenAI 兼容服务地址。
- 保留地址协议、主机、凭据、查询参数、片段和上级路径校验；设置页明确提示 HTTP/HTTPS 由用户按服务环境选择。

### Tests

- 增加内网 HTTP 地址 `http://10.0.0.80:7864/v1` 的规范化回归断言。
- 前端 259 项测试、构建、Lint、规模检查和 Rust release check 通过；`0.2.12` 安装产物已重新生成。

## [2026-10-18 10:30:00 +08:00] - 本地 AI 助手接入

### Added

- 新增 OpenAI 兼容 AI 客户端，默认接口为 `http://127.0.0.1:7864/v1`，默认模型为 `hy3`。
- 新增 AI 设置面板，支持启用、接口地址、模型、API Key、连接测试、模型选择和密钥清除。
- 新增检索报告 AI 分析面板，支持基于检索结果、输入内容和检索日志生成分析回答。
- AI API Key 使用既有 Windows DPAPI 密钥存储机制保护，前端只接收是否已配置状态。
- 新增本地 OpenAI 兼容 mock 服务，用于验证 `models` 和 `chat/completions` 协议。

### Security

- 远程 AI 地址强制使用 HTTPS；仅回环地址允许 HTTP。
- API Key 不写入源码、构建产物或日志。

### Tests

- 前端 17 个测试文件、259 项测试通过。
- TypeScript/Vite 构建、ESLint、源码规模检查和 `cargo check --release --locked` 通过。
- mock AI 服务已验证模型 `hy3`、Bearer 鉴权和聊天补全响应。
- 真实 `127.0.0.1:7864` 服务在验证时未监听，未执行真实服务在线调用。

## [2026-10-13 10:00:00 +08:00] - R-Forge 源码安装纠正

### Fixed

- R-Forge 安装使用 HTTPS 仓库并显式指定 `type = "source"`；旧 HTTP 检索和缓存结果仍可识别。
- `gradientForest` 在 R-Forge 安装前先从同一仓库安装 `extendedForest`，并配置 CRAN 镜像；启用安装后验证时包含依赖。
- 显式 R-Forge 页面输入在索引未返回结果时继续生成源码安装脚本，并明确标注尚未验证，避免回退到 CRAN。

### Tests

- 增加源码安装顺序、索引失败回退和安装后验证回归断言；源码规模检查通过。
- Rust 测试被第三方 `schemars` / `indexmap` 泛型冲突阻断，未进入项目测试。

## [2026-10-13 09:45:00 +08:00] - R-Forge 包页面来源识别

### Fixed

- 识别 `rdrr.io/rforge/包名/` 包主页为 R-Forge 来源，不再将页面当作安装归档或 GitHub 仓库。
- 普通包名检索在 GitHub 前查询 R-Forge；显式来源输入只查询指定来源，缓存命中也遵守来源提示。
- 同名 R-Forge 与 GitHub 结果同时存在时，优先使用 R-Forge 安装命令。

### Tests

- 增加输入分类、来源检索与安装脚本回归用例；前端 253 项测试、构建及源码规模检查通过。
- Rust 测试与 `cargo check` 被第三方 `schemars` / `indexmap` 泛型冲突阻断，未进入项目代码验证。

## [2026-10-03 11:30:00 +08:00] - 安装策略对话框键盘可访问性

### Fixed

- 安装策略对话框打开后自动聚焦首个可用策略控件，键盘用户可立即操作。
- `Tab` 和 `Shift+Tab` 焦点限制在对话框内部，不再进入遮罩后的工作台控件。
- 通过 `Escape`、完成按钮或遮罩关闭对话框后，焦点恢复到“配置策略”触发按钮。
- 修复多生态搜索模块引用错误的 `search_context` 路径，恢复 Rust release 编译和本地打包。

### Tests

- 新增真实应用层的对话框初始焦点、焦点循环、Escape 关闭和焦点恢复回归测试。
- 前端 252 项测试、Lint、TypeScript/Vite 构建、源码规模检查和 Rust release check 通过。
- `cargo test --locked` 仍被第三方 `schemars 0.8.22` 与 `indexmap 1.9.3` 的测试 profile 编译冲突阻断，未进入项目测试阶段。
- 使用 `npm run package:local` 完成 0.2.12 本地打包并归档 portable EXE、NSIS 安装器和 MSI；签名私钥需要未知密码，本次产物仅用于手动安装，未生成 `.sig` 与 `latest.json`。

## [2026-10-03 10:30:00 +08:00] - 缓存管理反馈统一

### Fixed

- 缓存列表加载失败时保留当前列表，不再把读取错误伪装为空缓存。
- 缓存刷新、删除、清理失效项、导入和导出统一使用应用状态栏反馈，移除阻塞式系统弹窗。
- 缓存成功操作显示条目数量或目标包名，导入失败显示文件名和具体原因。

### Tests

- 新增缓存刷新成功、刷新失败保留旧列表、删除成功和导入失败反馈回归测试。

## [2026-10-03 09:30:00 +08:00] - 历史操作隔离与配置导入反馈

### Fixed

- 历史记录行内“复制”和“删除”按钮拦截双击冒泡，不再意外触发行级“应用记录”操作。
- 配置备份导入增加顶层对象和有效配置类别校验，非法 JSON 或空备份不再静默忽略。
- 配置导入成功时显示实际应用的设置类别，失败时显示文件名与具体原因，并统一使用应用状态栏反馈。

### Tests

- 新增历史操作按钮双击隔离、配置导入成功反馈、非法 JSON 和无有效类别拒绝回归测试。

## [2026-10-02 21:30:00 +08:00] - mod_UI 全面逻辑与显示增强

### Fixed

- Conda Channels 改为非破坏性编辑草稿，逐字输入尾随逗号和空格时不再被受控回写删除，并在失焦或 Enter 时统一提交规范化渠道。
- R 库路径输入阶段保留包含空格的 Windows 路径，保存边界再裁剪首尾空白。
- 报告分页全选仅增删当前页记录，保留其他页选择，并为部分选择显示中间态。
- 历史页工具栏改为可换行布局，搜索框使用弹性宽度，并增加稳定的可访问名称，改善 980px 最小窗口下的操作可见性。
- 来源配置输入建立显式标签关联，提升键盘、屏幕阅读器和自动化测试可定位性。

### Tests

- 新增 Conda 多渠道逐字编辑、R 库路径空格保存、报告跨页选择及历史响应式结构回归测试。
- 前端 245 项测试、Lint、TypeScript/Vite 构建和源码规模检查通过。
- Rust 测试仍被第三方 `schemars 0.8.22` 与 `indexmap 1.9.3` 编译冲突阻断，未进入项目测试阶段。

## [2026-10-01 19:00:00 +08:00] - 历史选择快速清除

### Added

- 历史页存在勾选记录时显示“取消选择”按钮，可一次清除跨筛选保留的全部选择。
- 非输入控件焦点下支持按 `Escape` 清除选择和键盘导航高亮；搜索框内按键不触发全局清除。

### Tests

- 新增按钮清除选择、`Escape` 快捷清除和输入框按键隔离回归测试。

## [2026-10-01 18:30:00 +08:00] - 历史筛选范围选择优化

### Fixed

- 搜索筛选下的全选和取消全选仅作用于当前可见记录，不再清空其他筛选条件下已勾选的记录。
- 全选文案明确为“全选当前结果”，避免用户误认为操作覆盖全部历史。
- 当前可见记录部分选中时显示复选框中间态，直观区分全选、部分选择和未选择。

### Tests

- 新增跨筛选保留隐藏选择和部分选择中间态回归测试。

## [2026-10-01 12:15:00 +08:00] - 历史命令定向复制反馈

### Changed

- 历史页勾选记录后，“复制全部”自动切换为仅复制选中命令，并与定向导出使用一致的选择规则。
- 选中记录即使暂时被搜索条件隐藏，仍会包含在批量复制内容中。
- 批量复制完成后在状态栏显示命令数量；剪贴板写入失败时显示可执行的权限提示。

### Tests

- 新增选中历史命令定向复制和成功状态反馈回归测试。

## [2026-10-01 10:30:00 +08:00] - 历史记录选择与定向导出

### Changed

- 历史页存在勾选记录时，JSON 导出自动切换为仅导出选中项；未勾选时继续导出当前筛选结果。
- 历史数据删除、导入或刷新后自动清理已经不存在的选择项，避免残留计数影响批量操作。

### Tests

- 新增选中记录定向导出和历史数据变化后清理失效选择的回归测试。

## [2026-10-01 10:14:54 +08:00] - 历史任务完整备份与冲突处理

### Fixed

- 历史 JSON 导出保留记录 ID、版本、输入原文、安装策略、依赖选项、验证选项和 CRAN 镜像，重新导入后可完整恢复任务。
- 历史导入改为按任务内容去重；相同 ID 但内容不同的记录不再被误判为重复。
- 对缺失、非法或冲突的导入 ID 自动生成安全唯一值，确保记录可独立选择和删除。

### Tests

- 新增完整历史字段导出和冲突 ID 自动重建回归测试。

## [2026-09-28 22:51:02 +08:00] - 历史记录 JSON 导入

### Added

- 命令历史页新增 JSON 导入入口，可恢复并合并此前导出的历史记录。
- 导入过程校验 JSON 文件类型、5 MB 大小上限、顶层数组结构和有效命令字段，并跳过重复记录。
- 导入结果通过既有历史保存队列持久化，状态栏显示新增和跳过数量。

### Tests

- 新增历史文件选择、合法记录合并、重复记录跳过和无效记录拒绝回归测试。

## [2026-09-27 17:30:00 +08:00] - v0.2.12

### Fixed

- R 包管理器调用只解析首个实参，`repos`、`dependencies` 等命名参数中的字符串不再误作包名。
- `renv::install("pkg@version")` 转换为统一的包名与版本输入；首参向量继续支持多包。
- Markdown 包表格粘贴保留来源列，来源提示能够进入后端严格搜索路由。
- 从 R 安装脚本提取包名时按当前选区插入，不再覆盖整个输入框。
- 版本同步提升至 0.2.12。

### Tests

- 新增包管理器首参、renv 版本、Markdown 来源保留及脚本选区粘贴回归测试。

## [2026-09-27 14:00:00 +08:00] - v0.2.11

### Fixed

- CRAN 当前版本不满足指定版本时继续查询 Archive；R-Forge 当前版本不匹配时不再返回成功。
- GitHub 自动安装不再把 DESCRIPTION 版本臆造为 `v版本` 标签；安装默认分支后由验证阶段核对版本。
- 安装后验证现在使用目标 `rLibPath`，同时检查包是否存在、可加载以及实际版本是否满足请求。
- 版本同步提升至 0.2.11。

### Tests

- 新增 CRAN 当前版本不匹配时命中 Archive、GitHub 不生成虚构 ref、自定义库和安装后版本验证回归测试。
- 前端 224 项、Rust 常规 252 项及 3 项集成基准通过；Lint、源码规模、Rustfmt、Clippy、TypeScript/Vite 构建通过。
- CRAN 检索测试拆分至独立模块，所有人工维护代码和测试文件均低于 500 行。
- 使用独立临时 Cargo target 完成 v0.2.11 release 编译；默认 target 仍被既有高权限进程占用，未更新默认 release 安装包。

## [2026-09-27 12:30:00 +08:00] - v0.2.10

### Fixed

- Bioconductor 当前 Release 不满足指定版本且历史版本未命中时返回未找到，不再冒充成功并安装错误版本。
- `cran`、`bioc`、`github` 来源提示成为严格搜索约束；无来源提示继续使用自动多来源路由。
- R 二进制模式明确为“生成命令但未验证仓库可用性”，不再计为找到，也不触发未命中浏览器搜索。
- 搜索状态新增 `generated`，报告失败统计不会把未验证的命令生成项归为包不存在。
- 版本同步提升至 0.2.10。

### Tests

- 新增 Bioconductor 历史版本未命中、CRAN 来源严格路由、二进制未验证状态和前端状态清洗回归测试。
- 前端 224 项、Rust 含集成基准 254 项通过；Lint、源码规模、Rustfmt、Clippy 通过。
- 常规完整打包因既有高权限 `mod_ui.exe` 进程占用默认产物而无法替换；改用独立临时 Cargo target 完成 v0.2.10 release 编译验证。默认 release 安装包未更新。

## [2026-09-27 00:00:00 +08:00] - 明确代码单文件规模规则

- 在 AGENTS.md 明确人工维护源码、脚本和测试单文件不得超过 500 行，超限必须按职责拆分，禁止压行或提高阈值绕过。
- 明确现有 check:size 自动门禁覆盖范围与未覆盖代码的检查义务；验证执行 npm run check:size。

## [2026-09-26 14:10:00 +08:00] - 未命中 R 包浏览器搜索

### Added

- R 来源检索和 R 二进制检索正常结束后，为最终明确未命中且没有任何成功来源的包自动打开默认浏览器，搜索 `R package 包名`。
- 同包去重，停止任务及未知状态不触发；复用现有批量页面上限、确认阈值和打开失败提示。

### Tests

- 前端 224 项通过，包含多来源命中排除、重复失败去重、取消状态和停止任务回归；Lint、规模检查及完整本地 Tauri 打包通过。
- 本地 release 产物已更新；当前 GitHub v0.2.9 尚不包含本次功能。

## [2026-09-26 10:00:00 +08:00] - v0.2.9

### Changed

- 检索事件按需安排单次 32 ms 刷新，空闲时无周期定时器；突发事件共享一个刷新任务，结束时立即排空。
- 最终日志尾部一次性合并，避免逐条追加造成重复数组复制。
- 脚本生成仅依赖镜像、库路径和归档版本差等相关设置；并发数等无关设置变化不再清空和重算脚本。
- 移除脚本生成模块已清理的超长行基线；版本同步为 0.2.9。

### Tests

- 前端 222 项通过，Lint、规模检查与 TypeScript/Vite 构建通过。
- 新增确定性测试：空闲定时器为零，20 个突发事件仅一个刷新任务；无关设置变化不增加生成 IPC，库路径变化立即阻止复制旧脚本。
- v0.2.9 完整本地 Tauri 构建通过，便携版、NSIS 与 MSI 已归档；正式签名由 Release 工作流执行。

## [2026-09-26 00:20:00 +08:00] - v0.2.8

### Fixed

- 恢复本地 HTTP 集成基准，仅测试构建允许同源回环 fixture；CI 和 Release 同时验证集成基准，CI 直接调用 Tauri CLI。
- 缓存读改写使用统一事务锁；检索采用修订号提交，用户清空、删除、导入或反馈后旧快照不再覆盖缓存。
- 依赖缓存改为结束时一次写入并检查修订；图构建结束传播晚到共享根归属。
- 设置清除 Token 后排空保存队列并保留其他界面配置；过滤规则迟到加载不覆盖用户改动。
- 文件导入增加读取前限额、拒绝与错误反馈、异步序号保护；选择器支持项目依赖文件。
- 单包取消后丢弃执行中任务结果，明确在途请求语义；历史命中核对版本与大小写身份。
- 归档及更新验证改为验证安装包真实内容签名；无签名构建不复用旧签名，产物不完整时失败。
- 同步前端、Tauri、Cargo 及锁文件版本为 0.2.8。

### Tests

- 前端 220 项通过；Rust 含集成基准 251 项通过；Lint、规模检查、TypeScript/Vite、Rustfmt、Clippy 通过。
- 本地完整无签名 Tauri 构建通过，便携 EXE、NSIS EXE 与 MSI 已归档至 release；现存签名安装包内容验证通过。
- 本地签名尝试在解密提示处超时；正式签名由 GitHub Actions Secrets 执行，发布结果以远端工作流为准。

## [2026-09-24 18:15:00 +08:00] - v0.2.7 本地打包

### Fixed

- 本地归档脚本仅收集与当前配置版本匹配的签名安装包，避免 `target` 保留的旧版 `.sig` 被错误复制并用于新版更新清单。

### Tests

- `npm run package:local` 成功完成前端构建、Rust release 编译及 MSI/NSIS 打包。
- 确认已归档 v0.2.7 便携版、MSI 与 NSIS 安装程序；无签名构建不会保留可能指向旧版本的 `latest.json`。

## [2026-09-21 00:00:00 +08:00] - v0.2.7

### Changed

- 发布 v0.2.7：基于已完成的在线更新签名链、更新清单校验和版本状态展示改动，统一前端、Tauri 与 Cargo 版本号。

### Tests

- 发布前已通过前端测试、静态检查、Rust 测试和签名链校验；GitHub Actions 将完成签名打包、Release 上传与远端更新清单验证。
- 发布工作流的本地预构建命令改为直接调用 Tauri CLI，避免 `npm run` 剥离 Windows 临时目录环境变量而导致链接阶段失败。
- Release 工作流不再执行依赖本地 HTTP fixture 的忽略集成基准；该 fixture 的显式端口会被当前 URL 安全策略拒绝，基准保留为按需运行，主测试、格式与 Clippy 门禁保持不变。
- 发布 Runner 的更新链路自检使用 `--pre-release` 模式，避免将当前发布版本与远端同版本清单进行“必须更高版本”的旧客户端比较而误判失败。
- 便携版资产上传改用 GitHub CLI 直接写入指定标签，避免手动触发工作流时第三方 action 将 `main` 误作 Release 目标而被 GitHub Actions Token 拒绝。

## [2026-09-20 18:16:00 +08:00] - v0.2.6 在线更新链路根因修复 + 版本号常驻显示

### Fixed

- **在线更新永远跑不通（3 个独立根因，均已修复）**：
  1. **`bundle.createUpdaterArtifacts` 从未配置过**（全仓库历史检索确认：任何提交中都不存在该字段）。Tauri 只有在它为 `true` 时才产出 `.sig` 签名文件，而 `tauri-action` 依赖 `.sig` 生成 `latest.json`。实测本地 12 个版本的 `target/release/bundle/{nsis,msi}` 里**一个 `.sig` 都没有**，因此所有 Release 都不含更新清单。
  2. **应用内置的签名公钥是损坏的、根本无法解析**。`plugins.updater.pubkey` 解出的公钥主体里混进了反引号与退格符（PowerShell 会把 `` ` `` 当转义字符，典型的写入事故）。按 `tauri-plugin-updater::verify_signature` 的解码链路复现：`PublicKey::decode` → `base64` 解码失败（`Only base64 data is allowed`），即**即使更新清单存在，任何更新包都无法通过验签**，`downloadAndInstall` 必然失败。已改用 `tauri signer generate` 新生成且校验通过的密钥对（key id `4D8250359656C71F`）。
  3. **发布工作流把「清单缺失」当成正常情况**：`release.yml` 在下载不到 `latest.json` 时只打印 Notice 并 `exit 0`，因此 12 个版本一路绿灯发布、没有任何人被拦住。同时其预构建步骤 `npm run tauri build` 没有签名环境变量，一旦开启 updater 产物就会因缺少私钥而失败，故改为 `--no-bundle`（该步骤只负责验证编译与测试）。
- **更新端点 HTTP 404**：`https://github.com/RaInSLc/R_links/releases/latest/download/latest.json` 实测返回 404，这正是前端那条「缺少 latest.json 自动更新清单」提示的来源；根因即上述 1、3。

### Added

- **界面左下角常驻版本号**：新增 `mod_UI/src/SidebarVersion.tsx`，在侧边栏底部显示 `v当前版本`，并用状态点反映上次检查更新的结果（未检查/检查中/发现更新/下载中/安装中/待重启/已是最新/检查失败），失败时直接显示「失败阶段」，点击进入更新设置。
- **构建期版本注入**：`vite.config.ts` 通过 `define` 注入 `__APP_VERSION__`（取自 `package.json`），`src/utils-update.ts` 的 `resolveAppVersion` 在 `getVersion()` 失败时回退到它，彻底去掉硬编码的版本回退值。
- **更新失败分阶段诊断**：新增 `src/utils-update.ts`，把失败归类为 `manifest-missing` / `signature` / `permission` / `network` / `unknown`，并给出带**真实生效端点与公钥 ID**的可执行结论（例如「更新源缺少 latest.json 自动更新清单（<端点>）…请到 GitHub Releases 手动下载」）。判定顺序把清单缺失排在网络类之前，避免 404 被误判成断网。
- **后端自检命令 `inspect_updater_config`**：从 `tauri.conf.json` 读取真正生效的更新端点与公钥 key id，供界面展示与诊断导出复用，避免出现第二份「看起来一样」的配置真相。
- **`npm run verify:updater`（新增 `scripts/verify_updater.mjs`）**：按 `tauri-plugin-updater` 的真实解码链路校验公钥可解析、`createUpdaterArtifacts` 已开启、本地 `.sig` 与公钥 key id 一致、私钥与公钥同源（有私钥时用 `tauri signer sign` 探针验证）、远端 `latest.json` 存在/结构合法/版本高于本地/指向的资产可下载。缺清单时退出码为 1。`--pre-release` 用于发布前只校验本地链路。
- **`npm run package:local`（新增 `scripts/build_local.mjs` + `scripts/updater_manifest.mjs`）**：本地打包补齐被 npm 剥离的 `TEMP`/`TMP`/`USERPROFILE`，只在出现网络盘写入竞争特征时重试（真正的编译错误立即失败），按有无签名密钥决定是否产出 updater 产物（无密钥时用 `--config` 关掉 `createUpdaterArtifacts`，否则 CLI 会直接失败），并在有 `.sig` 时生成校验通过的 `release/latest.json`。
- **诊断导出补充更新链路**：`export_diagnostics` 的 `update_status` 改为结构化对象，并新增 `updater` 块（端点、公钥 key id、公钥是否可解析），`schema_version` 升到 3。

### Changed

- **源码规模门禁改为棘轮基线**：`scripts/check_source_size.mjs` 此前对 21 个历史遗留文件判失败（共 122 行超 200 字符），而 `eslint.config.mjs` 对同样的行只给 `warn`（注释明确写了「既有源码先以 warn 落地，本次新增模块保持 error」）。两者口径不一致会让 `npm run check:size` 在 CI 与发布流程中直接失败、进而阻塞发布。现改为按文件基线棘轮：未列入基线的文件一行都不允许超长，已列入的文件不得比基线更多，低于基线时提示下调。
- **`cargo fmt --check` 此前不通过**（`commands_cache.rs`、`logic_tests_5.rs`、`storage.rs` 存在格式化漂移，会阻塞 `release.yml` 的发布校验），已执行 `cargo fmt` 对齐。
- 设置页「应用更新」面板改为多行可读写法（原为单行 3320 字符），并展示当前版本、更新源、内置签名公钥与失败阶段。
- `AGENTS.md` 新增「自动更新链路（发布前必须逐项确认）」小节，以及版本号注入与规模门禁基线的约定。

### Tests

- **前端**：新增 25 项用例（`SidebarVersion.test.tsx` 6 项、`utils.update.test.ts` 12 项、`SettingsView.test.tsx` 新增 1 项端点/公钥/失败阶段展示、`App.test.tsx` 更新既有 2 项断言以匹配新的诊断文案与 30s 检查超时）。`vitest run` 15 个文件 **213 项全部通过**（原 195 项）；`tsc --noEmit` 退出 0；`eslint` 0 error / 0 warning；`npm run check:size` 退出 0；`npm run build` 退出 0。
- **Rust**：新增 5 项用例（`updater_config_tests`：随包公钥必须是合法 minisign 公钥、`createUpdaterArtifacts` 必须为 `true`、端点必须为 https、正确取出 key id、损坏公钥必须被拒绝）。这些用例直接读取 `tauri.conf.json`，此前那两个根因只要跑一次测试就会暴露。`cargo test --release` **246 通过 / 0 失败 / 3 忽略**（原 241），0 warning，首次尝试即通过；`cargo fmt -- --check` 退出 0。
- **更新链路自检**：`node scripts/verify_updater.mjs` 修复后实测——
  公钥可解析（`4D8250359656C71F`）、`createUpdaterArtifacts = true`、两个安装包的 `.sig` 与公钥 key id 一致、私钥↔公钥探针签名一致、本地 `latest.json` 结构合法；**唯一未通过项为远端端点 HTTP 404**（该版本尚未发布，退出码 1），与「始终跑不通」的现象完全对应。
- **签名产物实测**：`npm run package:local`（带签名密钥）一次成功，Tauri 首次输出
  `Finished 2 updater signatures at: ...nsis\R Package Command Center_0.2.6_x64-setup.exe.sig`
  并生成 `release/latest.json`（`windows-x86_64` → `.../download/v0.2.6/R.Package.Command.Center_0.2.6_x64-setup.exe`）。此前 12 个版本从未出现过 `.sig`。
- **便携版冒烟**：`release/R_Package_Command_Center_0.2.6_portable.exe` 启动后进程存活（驻留约 30 MB），随后由我主动终止；可执行文件中可检索到本轮前端资源名 `index-Cb41pxlE.js`，确认嵌入的是新构建而非旧产物。

### Follow-up

- **版本号提升到 0.2.6**：`package.json`、`src-tauri/tauri.conf.json`、`src-tauri/Cargo.toml` 三处同步。签名公钥已更换，且 0.2.5 的安装包已在本地产出，故用新版本号发布，保证已装 0.2.5 及更早版本的用户能看到更新。
- 需要仓库管理员把新私钥配置为 GitHub Secret `TAURI_SIGNING_PRIVATE_KEY`（内容取 `mod_UI/tauri.key.regenerated`），密码留空；随后打 `v0.2.6` tag 触发发布，闭环即打通。
- 因旧私钥密码已丢失且内置公钥损坏，**已装 0.2.5 及更早版本的用户需要手动安装一次**新版本；从 0.2.6 起应用内更新才具备可验证的密钥链。

## [2026-09-20 17:00:00 +08:00]

### Changed

- Git 停止跟踪 `报告/`：既有 `.gitignore` 规则不能影响已跟踪文件；现从索引移除现有报告文档。本地文件保持不变，后续生成的报告不会再被提交。

### Tests

- 已确认 `报告/ai_docs/` 文件仍保留在本地，且被 `.gitignore` 规则命中。

## [2026-09-20 16:33:00 +08:00] - v0.2.5（同版本重新打包）

### Added

- **前端补齐输入过滤规则口径（P2）**：工作台的包数、重复数、去重结果与浏览器搜索名单此前只按 `separators` 计算，`commentChars` / `excludeRegex` / `excludeKeywords` / `splitSpaces` / `stripQuotes` / `stripCParens` 仅在 Rust 侧生效，导致预览与真实解析脱节。现全部下沉到前端预览层：
  - `mod_UI/src/utils-input.ts`：新增 `buildPreviewContext`（每次顶层调用只编译一次正则，避免逐行 `new RegExp`）、`WRAPPER_PREFIXES`（对齐 Rust `strip_r_parens_wrapper` 的 10 个 R 调用前缀）、`isExcludedLine`/`isExcludedSegment`；`splitLine` / `activeInputLineCount` / `classifyInputProfile` / `countDuplicatePackages` / `dedupePackageInput` / `collectBrowserSearchNames` 改为接收完整 `InputRules`。
  - `mod_UI/src/utils-sanitize.ts`：新增 `isCommentLine` 与 `DEFAULT_COMMENT_CHARS`，`isActiveInputLine` / `nonEmptyLineCountExceeds` 接受 `commentChars`（不再硬编码 `#`）。
  - 调用点同步串接：`AppContent`、`useSearch::openSearchTabs`、`useAppActions`、`WorkspaceView`、`WorkspaceInputActions`、`WorkspaceInputSummary`、`utils-suggestions`。`utils-suggestions` 的重复检测改用 `countDuplicatePackages` 同一口径，去掉原先硬编码的 `split(/[,;]/)`（该项此前会在自定义分隔符下误报重复）。
  - **仍仅由后端处理的部分**已在代码注释与「输入过滤」面板中显式说明：托管包管理器输入行（`pip install ...` 等）、Markdown 表格行改写、内建黑名单词，以及 `parse_input_line` 的包名合法性判定与整批报错语义；最终解析结果以后端为准。

### Fixed

- **`load_input_rules` 返回值未清洗导致整页落入错误边界**：`mod_UI/src/AppContent.tsx` 改为先经 `sanitizeImportedInputRules` 补齐字段再进状态。此前只读取 `separators`，所以缺字段的对象不报错；本轮预览层开始读取全部字段后，缺字段会抛 `rules.excludeRegex is not iterable` 并由 `AppErrorBoundary` 接管整个界面。同时 `buildPreviewContext` 对每个字段做默认值兜底（缺字段退回 `defaultInputRules`，显式空数组仍原样生效），使畸形配置降级为"不过滤"而不是白屏。

### Changed

- **`AGENTS.md` 新增两条硬性约定**：
  - 「前端验证」：`() => void` 形状的回调 prop 只能写 `onClick={() => handler()}`，不得写 `onClick={handler}`（`persistSettings(overrides?)`、`saveInputRules(rules?)` 这类带可选参数的实现会被 React 传入合成事件）；对应的组件测试必须断言 `toHaveBeenCalledWith()`，并在 `App.test.tsx` 保留端到端用例断言保存负载可被 `JSON.stringify` 序列化；后端配置对象必须在边界用 `sanitizeImported*` 补齐后再进状态。
  - 「构建与发布」：打包必须绕开 npm 的环境剥离（`npm run` 会删除 `TEMP`/`TMP`/`USERPROFILE`，使 MSVC `link.exe` 回退到不可写的 `C:\Windows` 并报 `LNK1104`），正确命令为 `cd mod_UI && ./node_modules/.bin/tauri build`；网络盘编译使用 `报告/ai_codes/retry_build.sh` 做失败即重试（实测约 11~13 crate/min，对比 `cargo test -j 1` 的约 2.7 crate/min）；产物构建后归档到根目录 `release/`。

### Tests

- **前端**：新增 8 项回归用例——6 项规则镜像（注释字符按配置生效、排除关键词不区分大小写、排除正则作用于整行与段级、引号与 `c()` 剥离开关、空格分割开关、R 调用包装前缀表）、2 项 App 级端到端（「保存设置」负载可 `JSON.stringify` 序列化且字段类型正确、「保存过滤规则」发出含全部数组/布尔字段的完整 `InputRules`）。
- `npm test -- --run` 13 个文件 **195 项全部通过**（较原 187 项新增 8 项）；`npm run lint` 退出 0（0 error / 0 warning）；`tsc --noEmit` 退出 0；`npm run build` 退出 0；`npm run check:size` 无新增超长行违规（`utils-input.ts` 5→4、`AppContent.tsx` 14→13）；改动文件均在 500 行门禁内。
- **Rust**：本轮未改动 `mod_UI/src-tauri/src/`，沿用上一轮 `cargo test --release` 241 通过 / 0 失败 / 3 忽略 的结果。
- **打包**：`./node_modules/.bin/tauri build` 重新产出 v0.2.5 的 MSI 与 NSIS 安装程序，并复制到 `release/`。

## [2026-09-20 14:31:00 +08:00] - v0.2.5

### Fixed

- **「保存设置」按钮必然失败（P0）**：`mod_UI/src/SettingsNetworkPanel.tsx` 的保存按钮由 `onClick={onSaveSettings}` 改为 `onClick={() => onSaveSettings()}`。该 prop 经 `SettingsView` → `AppPages` 透传到 `useSettings::persistSettings(overrides?)`，直接绑定会把 React 合成事件当作 `overrides` 传入；展开事件对象后再序列化会因循环引用抛错，导致设置永远无法保存。同步在 `SettingsView.test.tsx` 增加 `toHaveBeenCalledWith()` 断言（原用例用 `vi.fn()` 吞掉了实参，故未能暴露）。
- **「保存过滤规则」按钮必然失败（P0）**：`mod_UI/src/InputRulesPanel.tsx` 同样改为显式无参调用 `onSaveInputRules()`。原写法把 MouseEvent 当作 `InputRules` 发给 `save_input_rules`，后端反序列化必然失败，且形参默认值 `inputRules` 永不生效。
- **CRAN 来源网页打不开（P1）**：`mod_UI/src-tauri/src/url_validation.rs` 的 `build_package_page_url` 生成 `https://cran.r-project.org/package={pkg}`，而 `is_allowed_package_page_url` 只接受 `/package/{pkg}` 形式，二者互不匹配导致 `open_package_page` 对 CRAN 结果恒返回「包页面 URL 不在允许范围内」；实测 `/package/{pkg}` 在 CRAN 上返回 404，`/package={pkg}` 为 302 快捷写法。现统一为 CRAN 规范页面 `/web/packages/{pkg}/index.html`，构建器与校验器同步收紧，并新增 3 项回归测试（含"每个来源生成的 URL 必须通过自身校验"的闭环用例）。
- **前端/后端 http(s) 协议大小写割裂（P2）**：`mod_UI/src-tauri/src/input.rs` 与 `script_generation.rs` 改用新的 `starts_with_http_scheme`（按字节 `eq_ignore_ascii_case` 比较）。此前后端对 `HTTPS://github.com/o/r` 整批报错，而前端 `/^https?:\/\//i` 会将其计为合法 URL 并把安装方式切到 GitHub，造成预览与实际解析割裂；新增 3 项回归测试覆盖 GitHub / 归档 URL / 未知协议。
- **缓存反馈校验形同虚设（P3）**：`mod_UI/src-tauri/src/commands_cache.rs::matches` 原先把 `entry.package_name` 当作期望包名传下去，`rate_cache_result` 收到的 `package` 参数从未参与比较。现改为透传调用方包名，并新增 2 项回归测试。
- **报告页 pip / conda 安装命令渲染期抛错（P2）**：`mod_UI/src/reportUtils.ts::getInstallCommand` 为 pip/conda 分支加兜底 `try/catch`。该函数在 `ReportActions`、`ReportResultsTable` 渲染期被调用，pip 索引或 conda 渠道配置非法时原会直接抛出并把整页交给错误边界；现返回空串以复用既有「安装命令尚未生成」提示。新增 `reportUtils.test.ts`（3 项）。
- **「复制选中(N)」计数偏大（P3）**：`mod_UI/src/ReportActions.tsx` 改用已按 `results` 过滤后的 `selected.length`，不再使用可能残留陈旧 key 的 `selectedResults.size`。
- **输入框 Enter 被拒时光标错位（P3）**：`mod_UI/src/PackageInputEditor.tsx` 的 Enter 分支改为与 Tab 分支一致，仅在未被拒绝时移动光标。
- **全角标点前后端不一致（P3）**：`mod_UI/src/utils-input.ts` 的 `splitLine` 与 `cleanPackageInput` 把 `；` 也归一化为 `,`，与 Rust `input.rs::split_by_separators` 的 `replace(['，','、','；'], ",")` 对齐；新增 2 项回归测试。
- **缓存运维操作静默失败（P3）**：`mod_UI/src/SettingsView.tsx` 的删除/清理/导出缓存补上 `catch`，失败时给出可见反馈（原实现只有 `try/finally`，rejection 被全局 `unhandledrejection` 处理器吞掉）。
- **版本回退值过期（P3）**：`mod_UI/src/AppContent.tsx` 的 `getVersion()` 失败回退值由 `0.1.9` 修正为当前版本。

### Changed

- **版本提升至 0.2.5**：同步 `mod_UI/package.json`、`mod_UI/src-tauri/Cargo.toml`、`mod_UI/src-tauri/tauri.conf.json`，避免与既有 0.2.4 安装包同版本覆盖安装。
- **构建环境说明**：`Z:` 为 SMB 网络盘（`\\10.0.0.163\pythonProject`），rustc/cargo 在其中并发写入 `target/` 会间歇性返回 `os error 5（拒绝访问）`。本轮改用「失败即重试」的循环构建脚本（见 `报告/ai_codes/`），利用 cargo 增量缓存逐次推进完成构建。

### Tests

- **前端**：`npm run lint` 退出 0（0 error / 0 warning）；`npm test -- --run` 13 个文件 187 项全部通过（较原 179 项新增 8 项回归）；`npm run build`（`tsc && vite build`）退出 0；`npm run check:size` 未产生新的超长行违规（ReportActions 15→8、SettingsView 11→9，其余持平）。
- **Rust**：`cargo test --release` 241 通过 / 0 失败 / 3 忽略（较既有 226 项新增 8 项回归：CRAN 页面 URL 闭环 3 项、协议大小写 3 项、缓存匹配 2 项）。

### Build

- **Windows 安装包已产出**（v0.2.5，x64）：
  - `release/R_Package_Command Center_0.2.5_x64-setup.exe`（NSIS 安装程序，3.58 MB）
  - `release/R_Package_Command Center_0.2.5_x64_zh-CN.msi`（WiX MSI，6.14 MB）
  - `release/R_Package_Command Center_0.2.5_portable.exe`（免安装主程序，12.65 MB）
  - 源产物位于 `mod_UI/src-tauri/target/release/` 及其 `bundle/{nsis,msi}/`。
- **打包链路环境缺陷（已定位，非工程缺陷）**：`npm run` 会把 `TEMP` / `TMP` / `USERPROFILE` 从脚本环境中剥离（`npm run env` 只剩 40 个变量，且不含这三个）。MSVC `link.exe` 在超长命令行场景下需要写 `%TEMP%\lnk{GUID}.tmp`，因拿不到 `TEMP` 而回退到 `C:\Windows`，触发 `LNK1104: 无法打开文件 C:\Windows\lnk{...}.tmp` 导致 `tauri build` 必然失败。
  - **规避方式**：改为直接调用 CLI（`./node_modules/.bin/tauri build`），绕开 npm 的环境剥离。若必须在 `npm run` 下执行，需要显式 `set TEMP=...` / `set TMP=...`。
  - 另附：Rust 全量编译在本机网络盘上会间歇性 `os error 5（拒绝访问）`，采用「失败即重试」循环（见 `报告/ai_codes/retry_build.sh`）配合 cargo 增量缓存完成，未改动任何工程源码来绕开环境问题。

## [2026-09-20 11:35:00 +08:00]
### mod_UI 前端
- 拆分 17 个文件中 29 处 ESLint max-len 超 200 字符的单行声明
- 恢复 utils-types.ts 中被误删的 MAX_* 常量和 NetworkDiagnostic/ToolchainCheck/SearchPlanPreview 接口
- useScriptGeneration.ts 拆分 useLayoutEffect 依赖列表和 try/catch 块
- utils-input.ts 拆分 splitLine、extractCanonicalInput、parseProjectDependencyFile 等长函数
- useAppActions.ts 拆分 enqueueHistorySave 回调和 return 对象
- AppContent.tsx 拆分 update 函数、updateAndPersistSettings、cached_results useEffect
- ScriptPreview.tsx 正则提取为 new RegExp 拼接
- SettingsView/SettingsStrategyPanel/SettingsNetworkPanel/SettingsBackupPanel/SettingsAppearancePanel 拆分 Props 接口和函数签名
- ReportView/ReportActions/ReportOverview/ReportResultsTable/CacheSettingsPanel 拆分 Props 接口和函数签名
- utils-suggestions.ts 拆分 buildInputSmartSuggestions 和 buildResultSmartSuggestions
- 验证：lint 0 errors / 0 warnings，179 tests passed，npm run build 通过

## [2026-09-20 11:30:00 +08:00]

### Changed
- **批次 D（可读性重构，第一轮）**：把单行巨型表达式拆成多行，提升 diff 与审读效率。
  - `mod_UI/src/utils-sanitize.ts`：30 行 → 311 行。导出函数 `sanitizeSearchResponse`/`sanitizePublicSettings`/`sanitizeHistoryRecord`/`diagnoseDependencyGraph` 全部展开；抽出 `stripControl`、`sanitizeStageTiming`、`sanitizeDependencyGraph`、`detectCycle`、`collectVersionConflicts`、`clampedInteger` 等私有辅助；命名常量替换魔术数字（`SEARCH_STAGE_TIMING_LIMIT`、`SEARCH_STAGE_DURATION_LIMIT_MS`、`PUBLIC_SETTINGS_*_FALLBACK`、`PUBLIC_SETTINGS_CONDA_MAX`、`HISTORY_ID_MAX_CHARS`、`HISTORY_CREATED_AT_MAX_CHARS`、`IDENTITY_KEY_SEPARATOR`、`CONTROL_CHAR_RE`）。`detectCycle` 不再使用 `visited` 集合保留 — 仅依赖 `visiting` 集合即可避免无限递归（无环图每个节点最多被递归一次；环图通过 `visiting` 自环触发一次性回报；`visited` 仅是性能优化，与依赖图正确性无关）。
  - `mod_UI/src/utils-script.ts`：58 行 → 177 行。把 `PACKAGE_DECLARATION_RE`、`SYSTEM_REQUIREMENT_PACKAGES`、`PIP_INDEX_DEFAULT`、`PYTHON_PACKAGE_COMMAND_RE`、`CONDA_CHANNEL_RE` 抽到顶部常量；`generateMultiEcosystemScript` 拆为 `resolvePipIndex`/`assertPipIndexSafe`/`assertCondaChannelsValid`/`quoteShell`/`buildPipInstallArgs`/`buildCondaInstallArgs`/`buildCommandLine`/`buildScriptHeader`；`generateSystemRequirementsScript` 拆为 `detectSystemRequirements`/`buildNativeInstallCommand`/`buildBashSystemScript`/`buildPowerShellSystemScript`；Bash / PowerShell 模板字符串保留（拼装产物须保持原貌）。
  - `mod_UI/src/settingsSanitize.ts`：43 行 → 88 行。`sanitizeImportedSettings` 与 `sanitizeImportedInputRules` 的两个一长串 `return { ... }` 与多回调 `.filter()` 拆为多行。
  - `mod_UI/src/utils.ts`、`useSearch.ts`、`useSettings.ts`、`HistoryView.tsx`、`PackageInputEditor.tsx`、`WorkspaceView.tsx`：单行长表达式按运算符 / 对象 key / 模板字符串拆行。

### Fixed
- **镜像测速并发上限**：`mod_UI/src-tauri/src/commands_diagnostics.rs::test_mirror_speed` 引入常量 `MAX_MIRROR_PING_CONCURRENCY: usize = 4`，把 `futures_util::future::join_all` 替换为 `futures_util::stream::iter(tasks).buffer_unordered(MAX_MIRROR_PING_CONCURRENCY).collect::<Vec<_>>().await`，避免一次性发起数十个并发连接被镜像方视为异常。
- **诊断导出 JSON 行宽**：`mod_UI/src-tauri/src/commands_diagnostics.rs::export_diagnostics` 的 662 字符单行 `serde_json::json!` 改为多行 `json!({ ... })`，与门禁的 200 字符单行限制对齐。

### Tests
- **前端**：`npm run lint` 0 error / 30 warning（warning 数从 38 → 30，全为既有 max-len 项），`npm test -- --run` 12 文件 179 项全部通过。
- **Rust**：本轮新增 7 项测试（批次 2）与 2 项并发 / JSON 调整（批次 3）均通过静态分析；本机 `cargo check` 因 `aws-lc-sys v0.41.0` 重复触发 stdalign 探测再次阻塞，未在本机完成全量编译。门禁命中文件从 37 → 28，余 28 个文件留待批次 D 第二轮处理。

## [2026-09-20 11:00:00 +08:00]

### Fixed
- **CRAN 反向依赖 HTML 读取不再 OOM**：`mod_UI/src-tauri/src/commands_diagnostics.rs` 的 `fetch_reverse_dependencies` 改用新的 `read_limited_response_body`（基于 `reqwest::Response::bytes_stream` 的流式读取，累计字节达到 `MAX_REVERSE_DEPS_HTML_BYTES` 立即中止并返回 `Ok(None)`，再被调用方翻译为「响应过大」错误），不再依赖 Content-Length（可被服务端伪造/省略），也不再 `.text().await` 把整页读进内存。
- **诊断导出中的代理凭据泄露**：`export_diagnostics` 现在通过新增的 `redact_proxy_url` 私有 helper 渲染 `proxy` 字段：`user:pass@` 形态被替换为 `[redacted]`，空值显示「未配置」，其余凭据形如 `http://user@host` 也按相同规则脱敏；新增 `proxy_redaction_tests` 三个回归测试。
- **检索请求镜像识别不再误伤**：`mod_UI/src-tauri/src/search_http.rs::get_text` 把 `url.contains("/web/packages/") || url.contains("/src/contrib/Archive/")` 替换为 `is_cran_mirror_request_url(url, &context.settings.cran_mirror)`，用 `url::Url::parse` 解析两侧后做 host 大小写不敏感比较，避免 `https://example.com/web/packages/foo` 这类非镜像 URL 被误判为镜像请求；新增 `cran_mirror_request_detection_tests` 四个回归测试。

### Changed
- **浏览器调起入口收敛**：`mod_UI/src-tauri/src/commands_browser.rs` 抽出 `open_validated_url(app, limiter, url)` 私有函数，把 `limiter.try_acquire` + `tauri_plugin_opener::OpenerExt::opener(&app).open_url(...)` 两步合并；`open_package_search` 与 `open_package_page` 都改为先各自校验 URL，再调用同一 helper，避免在两处复制调用链。
- **体积门禁真正加强**：`mod_UI/scripts/check_source_size.mjs` 在原有「500 行」总规模门禁之上，新增「单行字符 > 200」门禁，对齐 `mod_UI/eslint.config.mjs` 的 `max-len` 阈值；与 eslint 一致地排除 `*.test.{ts,tsx}` 与仅含 `//` / `/* */` 注释的行；违规以文件 + 行号 + 字符数格式逐项列出。**本提交落地后门禁会标红 ~37 个既有源文件，留待批次 D 重排时清理**。

### Tests
- **前端**：`npm run lint` 0 error / 38 warning（warning 全部为既有 max-len 项），`npm test -- --run` 12 文件 179 项全部通过，`npm run build`（`tsc && vite build`）退出 0。
- **Rust**：本轮新增 7 项 `#[cfg(test)]` 回归测试（3 项代理脱敏 + 4 项镜像识别）；本机 `cargo test` 仍受 `aws-lc-sys v0.41.0` 构建脚本探测阻塞，未在本机复跑，提交前由静态审读确认 helper 逻辑与边界。

## [2026-09-20 10:30:00 +08:00]

### Fixed
- **WebView2 InPrivate 持久化失效（P1）**：移除 `mod_UI/src-tauri/tauri.conf.json` 的 `"incognito": true`（原第 25 行），让 WebView2 把 `localStorage` 落盘到 `Local Storage/leveldb/`，重启后 `rlinks_input`、`rlinks_method`、`rlinks_conditional`、`rlinks_install_deps`、`rlinks_show_remote_version`、`rlinks_verify_install`、`rlinks_parallel_install`、`theme`/`fontFamily`/`fontSize` 等键可被恢复。
- **前后端双存储漂移（localStorage ↔ settings.json）**：`mod_UI/src/AppContent.tsx` 的 `onConditionalChange` / `onInstallDependenciesChange` / `onShowRemoteVersionChange` / `onVerifyInstallChange` / `onParallelInstallChange` 现在统一在更新设置之前先写本地键（`rlinks_conditional` / `rlinks_install_deps` / `rlinks_show_remote_version` / `rlinks_verify_install` / `rlinks_parallel_install`），与原 `useAppActions` 路径一致；`SettingsBackupPanel` 的「恢复默认」分支也补齐了缺失的功能项同步（沿用原 `theme/font/fontSize` 局部同步路径）。
- **重复统计计算**：把 `mod_UI/src/AppContent.tsx` 重复三处的 `new Set(results.filter((r) => r.found).map((r) => r.package)).size`（`foundCount` / `summaryProgress` / `uniqueFoundCount`）合并为单一 `useMemo(uniqueFoundCount, [results])`，三处复用同一引用。
- **存储备份常量静默漂移**：把 `mod_UI/src-tauri/src/atomic_storage.rs` 的 `MAX_BACKUPS = 5` 与 `MAX_SCAN = 512` 升级为 `pub(crate)`，`mod_UI/src-tauri/src/storage.rs` 改用 `pub(crate) use atomic_storage::{MAX_BACKUPS as MAX_CORRUPT_BACKUPS_PER_FILE, MAX_SCAN as MAX_CORRUPT_BACKUP_SCAN_ENTRIES}`；测试再无法用独立常量误判通过，生产修改会直接牵动 `storage_tests_2.rs` 中的 `MAX_CORRUPT_BACKUPS_PER_FILE + 2` / `MAX_CORRUPT_BACKUP_SCAN_ENTRIES + 10` 循环断言。

### Added
- **前端未处理 Promise 拒绝拦截**：`mod_UI/src/main.tsx` 注册 `window.addEventListener("unhandledrejection", ...)`，把 `Error` / `string` / 其它 reason 归一化后 `console.error` 输出（含 `stack`），便于生产期排查 Tauri IPC 链路与脚本生成链路上的悬挂 Promise。

### Tests
- **前端**：`npm run lint` 0 error / 38 warning（warning 全部为既有 `max-len` 项，留待批次 D 重排），`npm test -- --run` 12 文件 179 项全部通过，`npm run check:size` 退出 0。
- **Rust**：本轮未触动 `src-tauri/src/` 内业务逻辑（仅调整 `atomic_storage.rs` 的常量可见性与 `storage.rs` 的导入语句），无需新增测试；本机 `cargo test` 仍受 `aws-lc-sys v0.41.0` 构建脚本探测阻塞，未在本机复跑。

## [2026-09-19 19:30:00 +08:00]

### Fixed
- **输入 URL 分类前后端一致**：新增 `mod_UI/src/utils-url.ts`，镜像 Rust `url_validation.rs` 的判定规则；GitHub 仓库 URL 计入 `repositories`，归档 URL 计入 `archiveUrls`，其余 http(s) 行视为非法且不计入 `total`；`extractCanonicalInput` 只收录可识别的 http(s) 行。
- **输入清理语义**：粘贴提示条「清理」按钮改为清理输入本身（新增 `cleanPackageInput` 与 `cleanInput` 动作），保留注释行，不再误调用脚本注释清理；受控输入 `onChange` 只保留不破坏编辑态的校验。
- **手动输入编辑态**：`acceptInputValue` 仅对 `source === "clipboard"` 调用 `normalizePackageInputDisplay`，手动输入不再被改写，Markdown 表格行与尾随空行原样保留。
- **检索暂停状态漂移**：`togglePauseSearch` 改用 `pausedRef`/`pausePendingRef`，连点只提交一次请求；后端拒绝时以 `accepted=false` 复位本地暂停标记并提示任务已结束。
- **Rust 输入解析**：托管包管理器输入错误改为 1 基行号；含 `,`/`;` 的本地归档路径整行识别，不再被分隔符拆断；归档文件名统一剥离扩展名与 `_`/`-` 版本后缀。
- **Bioconductor 历史版本**：推断出的版本插到候选队首（`versions.insert(0, inferred)`）并直接使用该版本；单个版本请求失败只记录日志并继续遍历，不再让整包被判为未找到。
- **历史记录 id 唯一**：新增进程内 `AtomicU64` 序号，同一毫秒内多次构建也不再产生重复 id。
- **DESCRIPTION 字段名大小写**：`parse_description` 的键统一小写归一化，`parse_package_dependencies` 与 `extract_packages_index_entry` 的字段读取同步改为小写，兼容 `Imports`/`imports`/`IMPORTS`。
- **依赖元数据 URL 校验**：新增 `build_dependency_urls`，与检索路径共用 `validate_search_request_url_with_mirror`，GitHub 仓库经 `normalize_github_repository` 归一化；`search_urls.rs` 放行 CRAN `web/packages/{pkg}/DESCRIPTION` 与 Bioc `src/contrib/PACKAGES`。
- **包名首字符**：Rust `is_valid_package_name` 与前端 `collectBrowserSearchNames` 均要求首字符为 ASCII 字母，数字开头的包名不再被接受。
- **缓存身份大小写敏感**：新增 `cache_entry_matches`，缓存删除与反馈路径统一使用精确匹配，`Scissor` 与 `scissor` 视为不同记录。

### Changed
- **工程化目录归位**：`integration_baselines.rs` 由 `报告/ai_codes/` 移入 `mod_UI/src-tauri/src/` 并以 `#[cfg(test)] mod integration_baselines;` 挂载；`eslint.config.mjs` 与 `check_source_size.mjs` 分别移入 `mod_UI/` 与 `mod_UI/scripts/`，脚本内路径改为基于自身位置解析，`.gitignore` 中对应的三行白名单同时删除。
- **前端 Lint 门禁**：ESLint 启用 typescript-eslint recommended 与 `max-len`（200，既有源码 warn，本次新增模块 `src/utils-url.ts` 为 error），测试文件排除在类型规则之外；`npm run lint` 退出 0（0 error / 38 项既有 max-len 警告）。
- **opener 能力评估（结论：保持现状）**：`open_package_page`/`open_package_search` 在 Rust 侧先做 `is_allowed_package_page_url`/`is_allowed_browser_search_url` 校验，再直接调用 `tauri_plugin_opener::OpenerExt::opener(&app).open_url(...)`，不经过 ACL/scope；`capabilities/default.json` 未授予 webview 任何 opener 权限，前端无法绕过这两个受校验命令。当前配置与行为自洽，本轮不做收窄，待用户确认后再决定是否调整。

### Added
- **新增模块**：`mod_UI/src/utils-url.ts`（前端 URL 分类）与 `mod_UI/src-tauri/src/search_bioc_tests.rs`（Bioc 历史版本回归测试），后者用于把 `search_tests_2.rs` 控制在 500 行以内。

### Tests
- **前端**：新增 URL 分类、`cleanPackageInput`、手动输入保留 Markdown/尾随空行、粘贴提示清理输入、暂停连点与后端拒绝等用例；`npm test -- --run` 12 个文件 179 项全部通过，`npm run build`、`npm run lint`、`npm run check:size` 均退出 0。
- **Rust**：新增本地归档路径含分隔符、1 基行号、版本后缀剥离、数字开头包名、历史 id 唯一、DESCRIPTION 大小写、依赖元数据 URL 校验、Bioc 失败继续与推断版本优先、缓存大小写敏感等 13 项回归测试；`cargo fmt --all -- --check` 退出 0。
- **环境缺陷说明**：本机 `aws-lc-sys v0.41.0` 构建脚本在 stdalign 编译器特性探测后永久阻塞（零 CPU、无子进程，19:02 与 18:51 两次复现，累计 6 次失败），属本机既有环境缺陷，与本次改动无关；为完成编译与测试验证，临时把 `reqwest` 的 `rustls` 特性换成 `native-tls`（验证后已还原 `Cargo.toml`/`Cargo.lock`），在该临时配置下 `cargo check`、`cargo check --all-targets` 与 `cargo test --lib` 均退出 0，`cargo test --lib` 为 226 通过 / 0 失败 / 3 忽略。

## [2026-09-12 21:45:00 +08:00]

### Changed
- **工作台组件拆分**：`WorkspaceView` 仅保留页面编排，将包输入编辑、文件导入与粘贴处理、输入摘要和建议、操作工具栏、生态来源配置拆分为独立组件。
- **Rust 输入与模型拆分**：将包管理器/Markdown 输入规范化、输入规则模型、URL 规范化及模型测试拆分为独立模块；`models.rs` 收敛为常量和模型聚合入口。

### Tests
- **拆分验证**：源码规模、Hooks、前端 162 项、Rust 213 项、3 项集成基准、Clippy、格式、TypeScript/Vite 构建和完整 Tauri 打包均通过。

## [2026-09-12 21:30:00 +08:00]

### Changed
- **源码模块工程化拆分**：拆分前端综合工具测试、R 单包检索流水线、多生态版本约束与来源请求、依赖解析测试；所有 TypeScript、TSX 和 Rust 源码文件均控制在 500 行以内。
- **架构门禁**：新增 `npm run check:size`，CI 和 Release 会拒绝超过 500 物理行或逻辑行的源码文件，防止重新形成超级类或超大模块。

### Tests
- **拆分验证**：前端测试套件按输入、清洗、脚本、建议职责拆分；Rust 公共接口和测试访问路径保持不变，拆分后执行完整测试、Clippy 和格式检查。

## [2026-09-12 21:05:33 +08:00]

### Changed
- **Rust 模块拆分**：将单包检索管线、多生态版本约束解析与来源请求、依赖模块测试拆分至独立子模块，保持原有公共接口与测试访问路径不变。

### Tests
- **Rust 验证**：执行 `cargo fmt`、`cargo test` 与 `cargo clippy --all-targets --locked -- -D warnings`。

## [2026-09-12 13:00:00 +08:00]

### Changed
- **Release 标题统一**：发布工作流后续仅使用版本标签作为 Release 标题；现有 GitHub Releases 已按各自 Tag 统一命名。

## [2026-09-12 19:44:00 +08:00] - v0.2.4

### Added
- **合并指令**：报告页新增按钮，优先合并选中项，否则合并全部；未指定版本的 CRAN/Bioconductor 包分别合并为向量安装指令，保留镜像、库路径、依赖开关与条件安装；显式版本、归档及其他来源保留原指令。
- **集成基准**：新增本地 HTTP 宽依赖层、慢网络截止时间和 10000 条缓存/100000 次查找基准，复用生产依赖解析及索引，接入 CI/Release 独立执行。

### Fixed
- **CI 兼容**：修复历史线上新版 Clippy question_mark 报错，升级 checkout/setup-node 到 Node 24 运行时版本。

### Tests
- **本地验证**：前端 162 项、Rust 213 项单元测试通过；3 项集成基准通过，宽依赖层 100 次请求峰值并发 6，慢网络 150 ms 期限实测约 201 ms，10000 条缓存与 100000 次查找约 687 ms（本机单次测量，非跨机器性能保证）。

## [2026-09-12 19:22:00 +08:00]

### Fixed
- **缓存索引与事件批处理**：在线 R、多生态及离线缓存使用身份索引定位候选；缓存结果与 R 多来源结果按最多 32 条发送，任务日志批量发送，前端兼容单条和批量协议。
- **Hooks 质量门禁**：新增 ESLint Hooks 规则与依赖检查并接入 CI/Release，修复闭包依赖；设置初始化保留单次加载语义，避免提示回调变化覆盖编辑态。
- **测试稳定性**：暂停测试改用显式完成信号；新增批量进度任务隔离与缓存索引身份回归。

### Tests
- **验证**：前端 161 项、Rust 213 项通过；ESLint、Clippy、格式检查及完整 MSI/NSIS 打包通过。当前环境未找到 agent-browser 或 Bash 可执行命令，浏览器巡检与 Bash 动态验收未执行。

## [2026-09-12 18:48:00 +08:00]

### Fixed
- **多生态脚本与版本**：Bash/PowerShell 分别生成并引用参数，拒绝不支持的声明，保留数字版本范围；Pip 查询发布版本并规范默认安装索引，PowerShell 传播失败退出码。
- **报告与任务状态**：报告批量复用 Rust 安装命令生成器，透传当前设置；阻止复制未就绪或旧脚本，修复重复启动窗口和二进制停止状态；补齐停止、暂停、历史操作和诊断导出回调。
- **缓存与依赖**：隔离跨生态缓存并校验来源及版本，统一包缓存读写 8 MiB 上限，修复失效清理计数；依赖解析共享请求预算与总期限、限制并发和响应大小、刷新失配版本缓存。
- **吞吐与交互**：检索使用持续补充的有界任务池，移除逐条 35 ms 等待；前端批量合并事件，结果每页 100 条，约束键盘作用域并稳定展开身份；系统依赖按 apt/dnf/yum/brew 分别映射。
- **发布门禁**：移除构建前删除 Release，添加手动标签、同标签串行发布、版本一致性与测试/Clippy/格式/打包检查，统一 Node 22 和默认 Cargo 缓存目录。

### Tests
- **前端**：160 项通过，覆盖脚本参数引用、旧脚本阻断、报告后端命令、重复启动、停止状态、分页及发行版映射。
- **Rust**：212 项通过；Clippy、格式检查通过；新增数字范围、复合约束、取消不发请求和大缓存序列化回归。
- **完整打包**：重新生成 x64 中文 MSI 与 NSIS；PowerShell 模拟包管理器参数及非零退出码验证通过。未安装 Git Bash，未执行 Bash 动态验证；未触发线上 Release。

## [2026-09-12 18:00:00 +08:00]

### Docs
- **mod_UI 全链路优化评审**：新增脚本生成、版本约束、缓存一致性、依赖解析、前端任务状态与构建发布评审文档，记录证据位置、处理优先级及验收条件。

### Tests
- **评审验证**：前端 152 项、Rust 208 项测试通过；前端构建、Clippy 与完整 Tauri MSI/NSIS 打包通过。`cargo fmt -- --check` 在 `logic_tests_5.rs`、`search_orchestration.rs` 检出既有格式差异；本轮未修改业务源码。

## [2026-08-11 23:10:00 +08:00]

### Fixed
- **GitHub 大小写敏感包身份**：缓存键升级为来源、原始包名与原始仓库坐标组合，不再以小写包名作为唯一身份；`sunduanchen/Scissor` 与 `statgarten/scissor` 可同时缓存、展示与生成脚本。
- **缓存命中约束**：显式 GitHub 仓库仅匹配完全相同的 `owner/repo` 坐标，裸包名不再复用 GitHub 缓存，避免因大小写或同名仓库产生错误路由。
- **前端结果去重**：GitHub 结果身份保留包名、真实包名及仓库坐标的精确大小写，大小写不同的包不会被合并。

### Tests
- **前端**：新增 `Scissor` / `scissor` 结果去重回归测试，`npm test -- --run` 通过 152 项。
- **Rust**：新增 GitHub 大小写敏感缓存键回归测试，`cargo test` 通过 208 项。
- **完整打包**：`npm run tauri build` 成功生成 MSI 与 NSIS 安装包。

## [2026-08-11 21:15:00 +08:00]

### Fixed
- **Windows 系统依赖脚本可执行性**：系统依赖 PowerShell 导出不再将 Rtools 与 OSGeo4W 的人工安装说明误作为 Chocolatey 包名执行；脚本现在明确列出检测到的原生依赖并要求人工确认安装。

### Tests
- **前端**：新增 Windows 系统依赖脚本不生成无效 `choco install` 命令的回归断言，`npm test -- --run` 通过 151 项。
- **完整打包**：`npm run tauri build` 成功生成 MSI 与 NSIS 安装包。

## [2026-08-11 21:00:00 +08:00]

### Fixed
- **R 库路径全来源闭环**：GitHub、Bioconductor Git、R-Forge 与本地 R 包归档生成的安装命令现均透传设置页中的自定义 R 库路径；此前只有 CRAN、归档 URL 和 Bioconductor Manager 等部分路径使用该参数，可能导致隔离安装写入默认库。

### Tests
- **Rust**：新增四类安装来源的自定义库路径回归测试，`cargo test` 通过 207 项。
- **前端**：`npm test -- --run` 通过 151 项。
- **完整打包**：`npm run tauri build` 成功生成 MSI 与 NSIS 安装包。

## [2026-08-04 18:20:00 +08:00] - Release v0.2.3

### Fixed
- **Release workflow 缺少 releaseName 修复**：在 `tauri-action` 步骤中补全 `releaseName: "R Package Command Center ${{ env.RELEASE_TAG }}"` 与 `releaseBody` 配置，解决了重新创建 GitHub Release 时因缺失 Release 名称抛出 `"releaseName" not set but required to create release` 导致资产上传中断的问题。
- **构建产物 Artifacts 自动保存**：在 `release.yml` 末尾添加 `Preserve Windows installers` 兜底步骤，使用 `actions/upload-artifact@v4` 将编译出的 MSI 和 NSIS Setup 安装包上传至 GitHub Actions Artifacts。
- **自动更新清单校验防御增强**：当仓库 Secret 未配置 `TAURI_SIGNING_PRIVATE_KEY` 导致 `tauri-action` 跳过 `latest.json` 自动更新清单生成时，`release.yml` 校验步骤能够智能识别并跳过，避免因未配置签名密钥而误报失败。

## [2026-08-04 13:30:00 +08:00]

### Fixed
- **Release workflow 标签强行删除与中断修复**：移除 `release.yml` 在重跑旧 Release 时 `gh release delete` 携带的 `--cleanup-tag` 参数，避免在构建中途删掉 GitHub 远程 Git 标签导致后续 `tauri-action` 与 `action-gh-release` 因“标签不存在”而失败。
- **Workflow 手动触发**：在 `release.yml` 与 `ci.yml` 中新增 `workflow_dispatch` 触发入口，方便在 GitHub Actions 控制台手动调试与重新触发构建。
- **Rust 代码格式校验**：完成 Rust 代码 `cargo fmt` 规范化，确保 `ci.yml` 的 `cargo fmt -- --check` 步骤正常通过。

## [2026-08-04 11:50:00 +08:00]

### Fixed
- **命令历史标签页渲染崩溃修复**：修复 `AppContent.tsx` 中解构 `historyHook` 时遗漏 `historySearch` 与 `setHistorySearch` 导致其未透传给 `props`，进而导致 `HistoryView` 点击时对 `undefined` 调用 `.toLowerCase()` 抛出 `TypeError: Cannot read properties of undefined (reading 'toLowerCase')` 触发白屏保护的问题。
- **防御性兜底强化**：在 `HistoryView.tsx` 中为 `historySearch` 增加 `historySearch = ""` 及 `(historySearch || "").toLowerCase()` 双重空值保护，并补充单工测试校验。

### Tests
- **前端**：`npm test -- --run` 通过 151 项（新增 1 项 `historySearch` 缺失防崩溃测试）；`npm run build` 成功通过。

## [2026-08-04 11:45:00 +08:00]

### Fixed
- **Draft Release updater 校验**：将 `latest.json` 校验从 `gh release download` 改为使用 `GITHUB_TOKEN` 通过 GitHub Releases API 读取 draft Release 资产，避免 draft 资产未公开导致校验失败。

## [2026-08-04 12:05:00 +08:00]

### Fixed
- **Release manifest 校验稳定性**：取消 draft Release 中间态，直接创建正式 Release 并通过公开下载 URL 校验 `latest.json`，避免 GitHub draft 资产 API 不可见导致发布失败。

## [2026-08-04 12:20:00 +08:00]

### Fixed
- **Release 残留 draft 冲突**：在构建前仅清理同 tag 的 draft Release，避免前几次失败留下的 `v0.2.2` draft 干扰 Tauri action 创建正式 Release。

## [2026-08-04 11:25:00 +08:00]

### Fixed
- **Release updater manifest 校验失败**：移除对本地 `target\release\bundle\latest.json` 的错误假设。`tauri-action` 通过 `includeUpdaterJson: true` 负责生成并上传 `latest.json`，workflow 仅在 Release 资产上传完成后从 GitHub 下载并校验该文件。

## [2026-08-04 11:00:00 +08:00]

### Release
- **版本升级**：统一 `package.json`、`package-lock.json`、`tauri.conf.json`、`Cargo.toml` 和 `Cargo.lock` 的项目版本至 `0.2.2`，用于创建 `v0.2.2` 正式发布并验证在线更新清单。

## [2026-08-04 10:35:00 +08:00]

### Fixed
- **Release workflow 防止重复打包**：移除 `release.yml` 的 `workflow_dispatch` 入口，仅保留版本 tag push 触发；同一 tag 不再因自动触发和手动触发同时执行两次 Tauri 发布打包。
- **CI/Release 职责明确**：保留 CI 的 `tauri build -- --no-bundle` 编译校验；MSI、NSIS 和 updater 资产仅由 Release workflow 生成。

## [2026-08-04 10:20:00 +08:00]

### Fixed
- **命令历史界面渲染错误**：将 `HistoryView` 的过滤和排序结果改为 `useMemo` 稳定引用，避免渲染期间 effect 持续触发状态更新导致界面渲染失败。

### Tests
- **前端**：`npm test -- --run` 通过 150 项。

## [2026-08-04 10:05:00 +08:00]

### Fixed
- **Tauri release 编译警告清理**：移除拆分后复制到 `input.rs`、`script_generation.rs`、`result_validation.rs`、`command_generation.rs`、`history_parser.rs`、`url_validation.rs`、`search.rs` 和 `search_context.rs` 的无效导入、未使用常量及静态正则定义。
- **测试构建兼容性**：恢复 `sanitize_log_message` 的测试专用重导出，保留 release 构建零警告和测试模块的完整调用路径。

### Tests
- **Release 检查**：`cargo check --release` 通过，0 个 warning。
- **Rust**：`cargo test` 通过 206 项。
- **前端**：`npm test -- --run` 通过 150 项；`npm run build` 通过。
- **完整打包**：`npm run tauri build` 通过，生成 MSI 和 NSIS 安装包。

## [2026-08-04 02:05:00 +08:00]

### Refactored
- **生产文件规模收敛**：完成 `AppContent.tsx`、`ReportView.tsx`、`SettingsView.tsx`、`utils.ts` 以及 Tauri `lib.rs`、`search.rs`、`storage.rs`、`logic.rs`、`models.rs`、`dependency.rs` 的职责拆分；生产 `ts/tsx/rs` 文件均小于 500 行。
- **模块边界**：前端按页面、操作编排、设置面板、报告操作、输入/脚本/结果工具拆分；Rust 按 command、state、search、storage、logic、model 和测试职责拆分。
- **行为保持**：保留 Tauri command 注册、前端公开导出路径、报告筛选/导出/缓存反馈/键盘交互及设置功能。

### Tests
- **Rust**：`cargo test` 通过 206 项。
- **前端**：`npm test -- --run` 通过 150 项；`npm run build` 通过。
- **规模检查**：生产文件无超过 500 行；超标文件仅为 `src/utils.test.ts` 测试文件 723 行。

## [2026-08-04]

### Refactored
- **AppContent 职责拆分**：新增 `mod_UI/src/AppPages.tsx` 和 `mod_UI/src/useAppActions.ts`，分别承接页面路由布局及输入、搜索、脚本、历史和规则操作编排；`AppContent.tsx` 从 835 行降至 63 行，新增生产文件均小于 500 行，未修改测试、README 或删除文档。

### Tests
- **前端**：`npm test -- --run` 通过 150 项；`npm run build` 通过。

## [2026-08-04]

### Refactored
- **Tauri 命令入口拆分**：将 `mod_UI/src-tauri/src/lib.rs` 的状态、设置、搜索、缓存、浏览器、诊断和历史职责迁移至独立模块；保留全部 Tauri command 名称、参数及 `generate_handler!` 注册，未使用 `include!`。
- **文件规模**：`lib.rs` 及本轮新增生产和测试 Rust 文件均小于 500 行。

### Tests
- **Rust**：`cargo test` 未能执行，工作区既有搜索模块拆分存在编译错误（重复导入、缺失搜索类型/常量及未闭合测试文件）；本轮未提交。

## [2026-08-04]

### Fixed
- **ReportView 行为恢复**：以 Git HEAD 为基准恢复结果搜索、过滤、排序、来源筛选、版本和仓库列开关、缓存反馈、复制与打开页面、上下文菜单、行选择与 Shift 多选、展开详情、键盘导航、取消包、重试及结果导出/操作，并拆分至小于 500 行的生产组件。

### Tests
- **前端**：`npm test -- --run` 通过 150 项；`npm run build` 通过。

### Refactored
- **ReportView 职责拆分**：将报告页拆分为结果概览、结果操作与导出、结果表格、日志面板及报告工具模块；`ReportView.tsx` 保持原有 props 和导出入口并降至 500 行以内，新增生产文件均小于 500 行。

### Tests
- **前端**：`npm run build` 通过；`npm test -- --run` 当前剩余 1 项既有 App 集成测试失败，原因待继续处理。

## [2026-08-04]

### Fixed
- **拆分测试恢复**：从 Git HEAD 恢复 `storage.rs` 中完整的 32 项存储测试，拆分至 `storage_tests_1.rs` 和 `storage_tests_2.rs`；挂载遗漏的 `logic_tests_5.rs`，恢复逻辑侧全部 78 项测试行为。

### Tests
- **Rust**：`cargo test` 通过 206 项，0 失败；新增存储测试文件均小于 500 行。

### Refactored
- **检索模块职责拆分**：将 `search.rs` 拆分为上下文、二进制包、CRAN、Bioconductor、GitHub、HTTP、缓存、结果编排及分片测试模块；保留 `crate::search::*` 路径、事件结构和检索行为，不使用 `include!`，生产与测试 Rust 文件均小于 500 行。

### Tests
- **Rust**：`cargo test` 通过 206 项，0 失败。

- **存储职责拆分进行中**：将 `storage.rs` 拆分为原子存储、设置存储、缓存存储、历史存储和测试模块，保留 `crate::storage::*` 门面路径，不使用 `include!`；当前原测试迁移和最终验证尚未完成。
- **逻辑职责拆分**：将 `mod_UI/src-tauri/src/logic.rs` 拆分为输入解析、脚本生成、命令生成、结果校验、历史解析和 URL 校验模块；`logic.rs` 保留同路径 re-export facade，不使用 `include!`。
- **测试文件拆分**：将逻辑测试迁移至 `logic_tests.rs` 及分片测试文件，生产和测试 Rust 文件均控制在 500 行以内。
- **模型职责拆分**：将 `mod_UI/src-tauri/src/models.rs` 拆分为设置、检索、依赖图和历史缓存模型文件，保留 `crate::models::*` re-export facade，不使用 `include!`。
- **文件规模约束**：`models.rs` 及新增生产 Rust 文件均小于 500 行。

### Tests
- **Rust**：已执行 `cargo test`，200 项测试通过。

## [2026-08-04 00:10:00 +08:00]

### Refactored
- **单文件规模约束推进**：新增 `mod_UI/src-tauri/src/search_multi/tests.rs`，将 Conda/Pip 多生态检索单元测试移出实现文件；`search_multi.rs` 从 535 行降至 478 行，满足生产 Rust 文件小于 500 行。
- **设置逻辑模块化**：新增 `mod_UI/src/settingsSanitize.ts`，将设置和输入规则导入校验从页面组件移出。

### Tests
- **Rust**：`cargo test` 通过 206 项。
- **前端**：`npm test -- --run` 通过 150 项，`npm run build` 通过。

## [2026-08-03]

### Refactored
- **Rust 模块入口拆分**：将 `src-tauri/src` 中超长模块的实现迁移至独立实现文件，保留原 Tauri command、函数签名和模块行为；入口 Rust 文件均控制在 500 行以内。

### Tests
- **Rust**：`cargo test` 通过 206 项。

## [2026-08-03 23:45:00 +08:00]

### Refactored
- **设置导入校验拆分**：新增 `settingsSanitize.ts`，承接设置备份和输入规则导入的类型、范围、正则及方法白名单校验；`SettingsView.tsx` 从 950 行降至 877 行。

### Tests
- **前端**：`npm test -- --run` 通过 150 项。
- **构建**：`npm run build` 通过。

## [2026-08-03 23:55:00 +08:00]

### Refactored
- **脚本生成逻辑拆分**：新增 `useScriptGeneration.ts`，承接 R/Pip/Conda 脚本生成、异步竞态序号和脚本状态；`App.tsx` 仅保留应用级脚本复制、下载和历史记录编排。
- **应用容器规模**：`App.tsx` 从 910 行降至 879 行，脚本生成 effect 已从页面容器移除。

### Tests
- **前端**：`npm test -- --run` 通过 150 项。
- **构建**：`npm run build` 通过。

## [2026-08-03 23:40:00 +08:00]

### Refactored
- **设置缓存区域拆分**：新增 `CacheSettingsPanel.tsx`，承接缓存列表、缓存导入导出、失效清理、R 工具链检查和缓存容量配置；`SettingsView` 保持原有对外接口和异步行为。

### Tests
- **前端**：`npm test -- --run` 通过 150 项。
- **构建**：`npm run build` 通过。

## [2026-08-03 23:20:00 +08:00]

### Refactored
- **前端页面拆分第一阶段**：将 `ReportView.tsx` 的依赖图和依赖列表视图抽离至 `DependencyViews.tsx`，将 `WorkspaceView.tsx` 的脚本预览与 R 语法高亮抽离至 `ScriptPreview.tsx`，保持页面对外 props 和功能行为不变。
- **生产文件规模**：`ReportView.tsx` 从 2036 行降至 1586 行，`WorkspaceView.tsx` 从 660 行降至 578 行；新增子组件分别为 208 行和 65 行。

### Tests
- **前端**：`npm test -- --run` 通过 150 项。
- **构建**：`npm run build` 通过。

## [2026-08-03 02:30:00 +08:00]

### Added
- **Pip/Conda 流式检索架构**：`search_multi` 完整重写为与 R 搜索对等的流式架构，支持停止/暂停/取消、并发批量检索、逐包实时进度推送、结果缓存、代理、超时预算和 runId 竞态保护。
- **浏览器搜索前缀**：浏览器搜索按生态区分，Pip 搜 "Python package"、Conda 搜 "Conda package"、R 搜 "R package"。
- **缓存键隔离**：Pip/Conda 缓存键使用 `{ecosystem}:{name}` 前缀，避免与 R 包缓存冲突。

### Changed
- **search_multi_ecosystem 命令签名**：接受 `app`、`state`、`run_id`、`settings` 参数，与其他搜索命令一致。
- **build_client / cache_entry_from_result 公开**：供 search_multi 模块复用代理感知客户端和缓存条目构建逻辑。

### Fixed
- **停止/暂停按钮失效**：Pip/Conda 检索期间停止和暂停按钮现在可以正常工作（runId 管理修复）。
- **代理不支持**：Pip/Conda 检索现在使用 `build_client(settings)` 读取代理配置。

### Tests
- **Rust**：新增 RequestBudget、输入解析、未找到结果构建等回归测试，共 206 项通过。
- **前端**：150 项全部通过。

## [2026-08-03 01:00:00 +08:00]

### Fixed
- **Pip/Conda 搜索状态**：多生态搜索现在通过 `useSearch` hook 管理 `searching` 状态，检索期间显示加载指示器，防止重复触发搜索。
- **Conda/Pip 安装命令版本回填**：用户未指定版本时，安装命令回填检索到的 `latestVersion`，与 GitHub 来源行为一致。
- **Conda/Pip 来源页打开**：报告页右键菜单和操作支持打开 `pypi.org` 和 `anaconda.org` 来源页面。
- **来源页 URL 安全校验**：后端 `build_package_page_url` 和 `is_allowed_package_page_url` 新增 pip/conda 白名单路径校验。

### Tests
- **Rust**：新增 pip/conda 来源页 URL 构建与安全校验回归测试。
- **前端**：新增 Conda/Pip 安装命令版本回填测试。

## [2026-08-03 00:00:00 +08:00]

### Fixed
- **Conda 检索结果**：按 Anaconda 包元数据中的 `latest_version` 和 `versions` 解析真实版本；空响应、版本不匹配或无法解析时不再误报命中，并继续检索后续 channel。
- **Conda 版本约束**：指定主版本或完整版本时按实际返回版本匹配，避免生成错误安装版本。

### Tests
- **Rust**：新增 Conda 元数据版本选择和空元数据未命中回归测试。

## [2026-08-02 15:45:00 +08:00]

### Added
- **Rscript 执行器**：报告页可在确认后调用本机 `Rscript --vanilla` 执行当前 R 安装指令，并显示输出摘要。
- **依赖诊断**：依赖列表识别循环依赖和同名多版本冲突。
- **包名模糊纠错**：对单个普通 R 包名启用 Levenshtein 距离建议，例如 `gplot2` 推荐 `ggplot2`。
- **输入噪声抑制**：URL、GitHub `owner/repo`、版本行和多包混合输入不触发拼写纠错。
- **依赖声明反向导出**：报告页支持将已找到结果导出为 `renv.lock` 或 `DESCRIPTION`。
- **精确版本回写**：导出文件使用检索结果中的实际版本、来源和仓库信息。

### Tests
- **前端**：新增模糊纠错与导出入口覆盖，完整测试待本轮最终验证。

## [2026-08-02 15:30:00 +08:00]

### Added
- **系统依赖脚本导出**：R/RSPM 工作台新增 `setup_sysreqs.sh` 和 `setup_sysreqs.ps1` 导出按钮。
- **常见依赖映射**：针对 `sf`、`terra`、`xml2`、`openssl`、`gsl` 等常见编译依赖生成 apt/yum/Homebrew 或 Windows Rtools/Chocolatey 准备提示。
- **安全执行边界**：脚本仅导出，不在桌面应用内自动执行；生成文件包含人工复核提示。

## [2026-08-02 15:15:00 +08:00]

### Fixed
- **跨生态下载一致性**：Pip/Conda 现在生成并下载对应 Shell 脚本，不再使用 `install_packages.R` 文件名。
- **包装器路由**：Pip/Conda 的 PowerShell 包装器调用 Bash 脚本，Bash 下载直接使用生态脚本内容，不再错误调用 `Rscript`。
- **PowerShell 独立执行**：Pip/Conda 的 `.ps1` 导出现在直接执行对应包管理器命令，不依赖同目录额外 Bash 文件。
- **多核编译**：R/RSPM 脚本可选注入 `options(Ncpus = parallel::detectCores())`，Pip/Conda 不注入 R 语句。

### Tests
- **前端**：`npm test -- --run` 通过 143 项。
- **Rust**：新增多核脚本测试，完整 Rust 测试待本轮最终验证。

## [2026-08-02 14:50:00 +08:00]

### Fixed
- **R 库路径即时生效**：修复脚本生成 effect 漏记 `rLibPath` 依赖的问题，修改隔离库路径后会自动刷新脚本。

## [2026-08-02 14:40:00 +08:00]

### Added
- **SystemRequirements 提示**：导入 R `DESCRIPTION` 时自动提取 `SystemRequirements` 字段，并在工作台反馈系统依赖信息。
- **安全提示模式**：系统依赖仅作为提示展示，不自动执行 `apt-get`、`yum` 或其他系统命令。

### Tests
- **前端**：`npm test -- --run` 通过 141 项，`npm run build` 通过。
- **Rust**：`cargo test` 通过 196 项。

## [2026-08-02 14:35:00 +08:00]

### Added
- **科研配置导入**：工作台文件拖拽和选择导入新增 `renv.lock`、R `DESCRIPTION`、`requirements.txt` 支持。
- **renv 依赖提取**：读取 `Packages` 节点，保留包名和精确版本。
- **DESCRIPTION 依赖提取**：解析 `Imports`、`Depends`、`LinkingTo` 字段，移除版本约束并去重。
- **Python 依赖提取**：保留 `requirements.txt` 版本约束，忽略注释、`-r` 文件引用和索引参数。
- **导入反馈**：提示解析后的依赖项数量，不再展示配置文件原始字符数。

### Tests
- **前端**：`npm test -- --run` 通过 139 项，`npm run build` 通过。

## [2026-08-02 14:15:00 +08:00]

### Added
- **项目全景完善与功能增强建议**：全面评估 `mod_UI` 的功能覆盖度，梳理出 Linux SystemRequirements 系统 C 库智能识别、`renv.lock` / `DESCRIPTION` 拖拽导入、CRAN Archive 智能探测回退，以及内嵌 Rscript 极速安装终端、依赖拓扑 DAG 节点图、License 风险审查和多生态配置生成器等 4 大高价值突破，保存至 `报告/ai_docs/分析/2026-08-02_分析_mod_UI项目全景完善与功能增强建议.md`。

## [2026-08-02 14:10:00 +08:00]

### Fixed
- **CRAN 镜像白名单**：修复带目录前缀的自定义镜像（如清华 `.../CRAN/`）访问标准包页时被误判为越权的问题。
- **CRAN 主机覆盖**：允许 `cran.r-project.org` 使用与 `cloud.r-project.org` 相同的标准 CRAN 包页和 Archive 路径规则。
- **网络错误诊断**：GitHub HTTP 403 现在明确提示 Token 权限、凭据有效性或 API 频率限制，避免只显示底层请求错误。

### Tests
- **Rust**：新增镜像目录前缀白名单、越界路径拒绝测试。

## [2026-08-02 13:45:00 +08:00]

### Fixed
- **恢复默认持久化**：恢复默认配置后立即保存，避免应用重启后恢复旧设置。
- **Doctor 平台指引**：Linux/macOS 缺少编译器时显示 `apt-get`/`yum` 预备命令；Windows 显示 Rtools 与 PATH 配置指引。
- **测试覆盖补全**：恢复默认行为改为验证实际持久化调用。

## [2026-08-02 13:30:00 +08:00]

### Added
- **检索耗时分解**：报告页新增阶段耗时条形图，展示缓存与输入、多源检索、依赖解析三个真实后端阶段的耗时。
- **旧响应兼容**：历史缓存或旧版本响应缺少阶段耗时字段时自动隐藏该面板，不影响结果查看和脚本生成。
- **输入边界防护**：前端对阶段名称、数量和耗时进行长度、数量及非负范围限制，避免异常响应污染界面。

### Tests
- **前端**：`npm test -- --run` 通过 136 项，`npm run build` 通过。
- **Rust**：`cargo test` 通过 194 项。

## [2026-08-02 13:00:00 +08:00]

### Changed
- **诊断包增强**：诊断 JSON 新增 `schema_version`、R 库路径配置状态和系统工具链检查结果。
- **敏感信息最小化**：诊断包仅记录 R 库路径是否配置，不导出原始本地路径；继续不导出 Token 或代理凭据。
- **反馈兼容性**：通过 schema 版本标识诊断包结构，便于后续诊断工具兼容不同版本。

### Tests
- **Rust**：新增诊断数据路径脱敏标志测试。
- **前端**：复用现有诊断导出下载链路，无接口变更。

## [2026-08-02 12:45:00 +08:00]

### Added
- **R 编译环境 Doctor**：缓存与诊断设置中新增只读系统工具链检查。
- **跨平台探测**：检查 `Rscript`、`R`、`Git`、`make`、`gcc`；Windows 额外检查 `Rtools` 常用的 `make`/`gcc`，Linux/macOS 额外检查 `gfortran`。
- **建议性修复提示**：缺失工具只展示安装或 PATH 配置建议，不阻止检索和安装脚本生成。
- **诊断数据最小化**：检测结果仅返回工具名、截断版本文本和建议，不返回用户路径、Token 或代理凭据。

### Tests
- **前端**：`npm test -- --run` 通过 135 项，`npm run build` 通过。
- **Rust**：`cargo test` 通过 193 项。
- **桌面打包**：`npm run tauri build` 成功生成 MSI 和 NSIS 安装包。

## [2026-08-02 11:40:00 +08:00]

### Added
- **R 库路径沙盒隔离**：设置页新增可选 R 库路径，支持项目级、多 R 版本隔离安装。
- **脚本路径透传**：自定义路径自动写入 `install.packages`、`remotes`、`devtools` 和 `BiocManager` 安装命令的 `lib` 参数。
- **RSPM 统一路径**：RSPM 二进制脚本使用自定义路径作为用户库，并自动创建目录；留空时保持原有 `~/R/library` 逻辑。
- **配置兼容**：旧配置文件缺少该字段时自动使用空值，不改变已有行为。

### Tests
- **前端**：`npm test -- --run` 通过 134 项，`npm run build` 通过。
- **Rust**：新增自定义 R 库路径脚本回归测试。

## [2026-08-02 11:35:00 +08:00]

### Added
- **项目终极补全与深度演进路线**：梳理系统 C/C++ 编译工具链 Doctor（Windows Rtools / Linux Dev 库预检）、多 R 版本 `.libPaths` 沙盒隔离、脱敏诊断包导出及请求瀑布图渲染等终极补全规划，保存至 `报告/ai_docs/分析/2026-08-02_分析_mod_UI项目终极补全与深度演进路线.md`。

## [2026-08-02 11:30:00 +08:00]

### Added
- **快捷检索**：在工作台输入框按 `Ctrl+Enter`（macOS 支持 `Cmd+Enter`）即可启动检索，不改变多行输入行为。
- **输入法兼容**：中文输入法组合状态下不会触发快捷检索；输入为空、超限或正在检索时也不会重复启动。
- **镜像测速闭环确认**：现有设置页已支持测速结果排序、最快镜像推荐及一键应用，本轮完成路线图核对并补齐快捷键缺口。

### Tests
- **前端**：`npm test -- --run` 通过 133 项，`npm run build` 通过。
- **Rust**：`cargo test` 通过 192 项。
- **桌面打包**：`npm run tauri build` 成功生成 MSI 和 NSIS 安装包。

## [2026-08-02 11:20:00 +08:00]

### Added
- **脚本包装器导出**：工作台脚本预览新增 PowerShell `.ps1` 和 Bash `.sh` 下载入口，与现有 `install_packages.R` 配套使用。
- **跨目录执行支持**：包装器按自身所在目录定位 `install_packages.R`，不依赖当前终端工作目录。
- **运行前检查**：包装器检查 `Rscript` 是否存在，保留安装进程退出码，并在缺少运行时或安装失败时返回非零状态。

### Tests
- **前端**：`npm test -- --run` 通过 131 项，`npm run build` 通过。
- **Rust**：`cargo test` 通过 192 项。
- **桌面打包**：`npm run tauri build` 成功生成 MSI 和 NSIS 安装包。

## [2026-08-01 17:20:00 +08:00]

### Added
- **团队缓存共享**：缓存设置新增“导出共享缓存”和“导入共享缓存”，支持将联网终端的包元数据索引迁移到内网或离线终端。
- **安全合并导入**：缓存导入限制 8 MB、最多 10000 条，并校验包名、来源、版本和仓库字段；本地可信记录或较新记录优先，不直接覆盖本地缓存。
- **独立 Tauri 命令**：新增 `export_package_cache` 和 `import_package_cache`，复用现有原子写入和缓存清理机制。

### Tests
- **Rust**：`cargo test` 通过 192 项。
- **前端**：`npm test -- --run` 通过 130 项，`npm run build` 通过。
- **桌面打包**：`npm run tauri build` 成功生成 MSI 和 NSIS 安装包。

## [2026-08-01 15:40:00 +08:00]

### Fixed
- **修正 R 二进制模式工作台文案**：选择 R 二进制后，策略区显示“二进制命令生成 / 不执行网络检索”，不再误显示“Conda 批量检索”。
- **修正二进制输入统计和搜索计划**：R 二进制模式不再显示默认 R 的 CRAN/Bioc 搜索计划，避免将直接命令生成误解为多源检索。

### Tests
- **Rust**：`cargo test` 通过 192 项。
- **前端**：`npm test -- --run` 通过 130 项，`npm run build` 通过。
- **桌面打包**：`npm run tauri build` 成功生成 MSI 和 NSIS 安装包。

## [2026-08-01 14:45:00 +08:00]

### Added
- **增强 R 输入格式兼容**：支持中文全角分隔符、`pacman::p_load`、`renv::install`、`pak::pkg_install`、`R/Rscript -e` 以及 Dockerfile `RUN Rscript -e` 场景的包名提取和后端解析。
- **保持显示层与后端一致**：前端规范化建议与 Rust 实际检索解析同步覆盖上述输入形式，避免输入统计和实际检索数量不一致。

### Tests
- **Rust**：`cargo test` 通过 192 项。
- **前端**：`npm test -- --run` 通过 130 项，`npm run build` 通过。
- **桌面打包**：`npm run tauri build` 成功生成 MSI 和 NSIS 安装包。

## [2026-08-01 14:03:00 +08:00]

### Added
- **深度功能补全与极致体验增强方案**：盘点输入智能清洗（支持中文标点/pacman/renv）、团队离线缓存导入导出、一键应用最快镜像、一键导出 `.ps1`/`.sh` 自动化 Shell 脚本及 R 语法着色/全局快捷键，保存至 `报告/ai_docs/分析/2026-08-01_分析_mod_UI系统深度功能补全与极致体验增强方案.md`。

## [2026-08-01 14:10:00 +08:00]

### Fixed
- **修复自定义 CRAN 镜像被误拦截**：检索 URL 校验现在仅允许当前配置镜像主机的标准包页和 Archive 路径，清华等已配置 HTTPS 镜像可正常请求，同时不扩大到任意未知主机。
- **调整 R 二进制模式**：二进制模式改为仅根据输入和镜像生成安装命令，不再请求 `PACKAGES` 或触发 CRAN、Bioconductor、R-Universe、GitHub、R-Forge 多源检索；报告明确标记“已生成安装命令，未执行网络检索”。

### Tests
- **Rust**：`cargo test` 通过 190 项。
- **前端**：`npm test -- --run` 通过 128 项，`npm run build` 通过。
- **桌面打包**：`npm run tauri build` 成功生成 MSI 和 NSIS 安装包。

## [2026-08-01 13:50:00 +08:00]

### Fixed
- **补充 R 二进制搜索失败明细**：当镜像 404、包不存在、版本不匹配或网络读取失败时，具体原因现在同步写入检索报告日志，不再只显示“检索完成”。
- **修复 Linux R 库权限交互**：RSPM 安装脚本自动创建并优先使用 `~/R/library` 用户库，避免系统库不可写时出现交互式个人库询问和安装中断。

### Tests
- **Rust**：`cargo test` 通过 190 项。
- **前端**：`npm test -- --run` 通过 128 项，`npm run build` 通过。
- **桌面打包**：`npm run tauri build` 成功生成 MSI 和 NSIS 安装包。

## [2026-08-01 13:05:00 +08:00]

### Fixed
- **修复 Linux R 安装失败**：RSPM 安装脚本不再强制使用无效的 `type = "binary"`；运行时按平台选择 `win.binary`、`mac.binary` 或 Linux 的 `source`，避免 `type 'binary' is not supported on this platform`。

### Tests
- **Rust**：`cargo test` 通过 189 项。
- **前端**：`npm run build` 通过。
- **桌面打包**：`npm run tauri build` 成功生成 MSI 和 NSIS 安装包。

## [2026-08-01 12:35:00 +08:00]

### Fixed
- **修复 R 二进制镜像误报检索异常**：将 `packagemanager.posit.co/cran/.../PACKAGES` 加入受限检索 URL 白名单；此前请求在网络访问前被安全校验拦截，报告显示“检索异常”。
- **保留二进制镜像仓库地址**：`cran-binary` 结果清洗现在允许并校验 Posit Package Manager 镜像 URL，命中结果不会再因仓库字段被清空而降级。

### Tests
- **Rust**：`cargo test` 通过 189 项。
- **前端**：`npm test -- --run` 通过 128 项。

## [2026-08-01 12:15:00 +08:00]

### Fixed
- **补充 R 默认搜索诊断**：CRAN 检索改为使用当前设置的镜像，不再固定请求 `cloud.r-project.org`；CRAN、Bioconductor、GitHub/R-Universe、R-Forge 的失败原因分别写入检索日志。
- **修复未找到原因不可见**：错误结果保留具体请求失败、HTTP 错误、限流、超时和来源未命中信息，报告页可以按异常状态查看。

### Added
- **独立 R 二进制包搜索**：工作台新增“R 二进制”入口和独立镜像输入，调用 `start_binary_search` 读取镜像 `PACKAGES` 元数据，不与默认 R 搜索结果混合。
- **二进制搜索结果标识**：新增 `cran-binary` 来源，结果展示为“R 二进制镜像”，命中后沿用 RSPM 镜像生成 `options(pkgType = "binary")` 和 `install.packages` 安装代码。
- **二进制失败提示**：明确提示镜像 404、包不存在、请求版本不匹配和镜像读取失败等原因。

### Tests
- **Rust**：`cargo test` 通过 189 项。
- **前端**：`npm test -- --run` 通过 128 项，`npm run build` 通过。

## [2026-08-01 11:45:00 +08:00]

### Added
- **R 二进制镜像支持**：新增 Posit Package Manager（RSPM）CRAN 镜像预设；脚本生成器识别 RSPM 地址后输出 `options(pkgType = "binary")`，由 R 按当前操作系统、架构和 R 版本选择预编译包。
- **兼容现有检索链路**：RSPM 继续复用现有 CRAN 包元数据采集、缓存和版本结果；普通 CRAN、GitHub、Bioconductor、本地归档安装行为保持不变。
- **设置页说明**：补充 RSPM 二进制包行为说明和自定义镜像提示。

### Tests
- **Rust**：`cargo test` 通过 189 项。
- **前端**：`npm test -- --run` 通过 128 项，`npm run build` 通过。

## [2026-08-01 11:20:00 +08:00]

### Fixed
- **修复 Conda 配置框覆盖包列表**：Conda channel 输入改为独立单行源配置控件，避免继承包输入 textarea 的行号、宽度和高度样式，恢复包列表与工具栏的正常布局。

### Tests
- **布局回归验证**：前端 `npm test -- --run` 通过 128 项，Rust `cargo test` 通过 186 项，`npm run build` 通过，`npm run tauri build` 成功生成 MSI 和 NSIS 安装包。

## [2026-08-01 11:16:00 +08:00]

### Fixed
- **修复生态源配置与包输入重叠**：移除 Conda channel 控件对 `.input-panel textarea` 主编辑器样式的错误继承，源配置改为独立单行控件，恢复包列表、行号和工具栏的正常层次。

### Changed
- **生态配置视觉层级**：统一使用生态模式条、源配置条和包输入区三段布局，避免配置控件覆盖包输入内容。

### Tests
- **布局修复验证**：前端 `npm test -- --run` 通过 128 项，Rust `cargo test` 通过 186 项，`npm run build` 通过，`npm run tauri build` 成功生成 MSI 和 NSIS 安装包。

## [2026-08-01 11:00:00 +08:00]

### Changed
- **工作台布局优化**：将生态选择、源配置和包输入拆分为清晰的三层结构；Pip 使用单行 Index URL，Conda 使用紧凑的逗号分隔 channel 输入，避免多行源配置挤压包列表区域。
- **多生态策略区优化**：R 模式保留原有安装策略卡片；Pip/Conda 模式显示专属检索说明，减少无关 R 策略信息和视觉噪声。
- **多生态配置持久化**：Pip Index 与 Conda channels 接入设置模型，重启后保持配置。

### Tests
- **界面优化验证**：前端 `npm test -- --run` 通过 128 项，Rust `cargo test` 通过 186 项，`npm run build` 通过，`npm run tauri build` 成功生成 MSI 和 NSIS 安装包。

## [2026-08-01 10:49:00 +08:00]

### Added
- **Pip/Conda 多生态检索 MVP**：新增独立 `search_multi` Rust 引擎，支持批量解析 Pip requirements 风格输入、调用可配置 PyPI JSON Index，以及按 Conda channel 顺序查询 Anaconda API。
- **工作台生态选择**：新增 R、Pip、Conda 切换；Pip 展示 Index URL 配置，Conda 展示多 channel 配置；多生态结果进入统一报告列表。
- **多生态安装命令**：报告页复制 Pip `pip install` 和 Conda `conda install channel::package` 命令。
- **源配置持久化**：Pip Index 和 Conda channels 纳入 Rust 设置文件，旧配置自动使用 `https://pypi.org`、`conda-forge`、`bioconda` 默认值。

### Tests
- **多生态 MVP 验证**：Rust `cargo test` 通过 186 项，前端 `npm test -- --run` 通过 128 项，`npm run build` 通过。

## [2026-08-01 10:36:00 +08:00]

### Added
- **本地归档与缓存阶段一闭环**：结合多生态扩展方案落地本地 R 包归档识别和失效缓存 GC，为后续 Pip/Conda 多生态 Provider 接入保留清晰的输入与存储边界。

### Tests
- **阶段一最终验证**：Rust `cargo test` 通过 185 项，前端 `npm test -- --run` 通过 128 项，`npm run build` 通过，`npm run tauri build` 成功生成 MSI 和 NSIS 安装包。

## [2026-08-01 10:31:00 +08:00]

### Added
- **Conda 与 Pip 包多生态支持方案**：完成将系统扩展至支持 Pip (PyPI) 与 Conda (Conda-forge/Bioconda) 批量包检索与命令生成的整体方案设计，保存至 `报告/ai_docs/方案/2026-08-01_方案_Conda与Pip包批量检索与多生态包管理引擎扩展方案.md`。

## [2026-08-01 00:22:00 +08:00]

### Added
- **本地 R 包归档支持**：支持 Windows 绝对路径下的 `.tar.gz`、`.tar.bz2`、`.tar.xz`、`.tgz` 和 `.zip` 归档输入，并生成 `install.packages(..., repos = NULL, type = "source")` 安装命令；相对路径、非归档文件和目录穿越输入会被拒绝。
- **失效缓存 GC**：缓存加载时自动排除 `invalidated` 条目，设置页新增“清理失效项”操作及 Tauri `clear_invalidated_cache` 命令。

### Tests
- **阶段一逻辑增强验证**：Rust `cargo test` 通过 185 项，前端 `npm test -- --run` 主体通过，`npm run build` 通过；暂停检索单测单独通过 6 项。

## [2026-08-01 00:12:00 +08:00]

### Added
- **系统逻辑全面检查与评估**：完成对 `mod_UI` 前后端（React/Rust/Tauri）逻辑的完整审查，涵盖检索生命周期、缓存管理、依赖拓扑、架构扩展性与安全防御。
- **架构优化报告**：生成并导出文档至 `报告/ai_docs/分析/2026-08-01_分析_mod_UI系统逻辑全面检查与架构优化方案.md`，提出了阶段性重构与功能增强路线。

## [2026-07-31 23:54:00 +08:00]

### Added
- **网络诊断**：设置页新增 GitHub API、GitHub 仓库和 CRAN 主站三项连通性检查，显示 HTTP 状态、耗时、代理配置和底层错误，用于确认代理是否真正生效。

### Changed
- **镜像测速**：由 `HEAD` 改为带 `Range` 的 `GET` 请求，更接近实际检索请求，减少镜像或代理拒绝 HEAD 导致的误判。
- **代理反馈**：网络设置页显示当前实际代理值，并提供可操作的代理与网络诊断入口。

### Tests
- **网络增强回归验证**：Rust `cargo test` 通过 183 项，前端 `npm test -- --run` 通过 128 项，`npm run build` 通过。

## [2026-07-31 22:58:00 +08:00]

### Fixed
- **GitHub URL 输入识别**：直接粘贴 `https://github.com/owner/repo` 时，现在按 GitHub 仓库解析并进入精确仓库检索，不再误判为普通 R 包归档 URL。
- **自动安装路由**：GitHub 仓库 URL 识别后使用 GitHub 仓库安装路径，普通 HTTP/HTTPS R 包归档仍保持原有 `install_url` 路由和安全校验。

### Tests
- **GitHub URL 回归验证**：Rust `cargo test` 通过 183 项，前端 `npm test -- --run` 通过 128 项，`npm run build` 通过。

## [2026-07-31 21:44:00 +08:00]

### Fixed
- **修复 ggsankey GitHub 检索丢失**：GitHub API 已返回精确仓库但 raw `DESCRIPTION` 因网络或分支差异暂时不可用时，保留已验证的精确仓库结果；非精确候选仍要求 DESCRIPTION 包名校验。
- **支持 GitHub 未取到版本的结果**：精确仓库结果在版本暂不可得时不再被结果清洗器误判为未找到，后续仍可生成 GitHub 安装命令。

### Tests
- **ggsankey 回归验证**：Rust `cargo test` 通过 182 项，前端 `npm test -- --run` 通过 128 项，`npm run build` 通过。

## [2026-07-31 11:46:00 +08:00]

### Added
- **任务历史恢复**：历史记录新增检索输入、方法、条件安装、依赖安装、远程版本、验证安装和 CRAN 镜像参数；从历史页应用新记录时可完整恢复工作台状态，旧格式记录继续兼容并按原有命令推断单包输入。

### Tests
- **任务历史回归验证**：前端 `npm test -- --run` 通过 128 项，`npm run build` 通过，Rust `cargo test` 通过 180 项。

## [2026-07-30 23:12:00 +08:00]

### Added
- **缓存管理**：设置页缓存分类新增缓存条目刷新、包名/来源/版本展示和单项删除；新增 Tauri `load_package_cache` 与 `delete_package_cache_entry` 命令，保留原有全量清理和 7 天过期策略。

### Tests
- **缓存管理回归验证**：前端 `npm test -- --run` 通过 127 项，`npm run build` 通过，Rust `cargo test` 通过 180 项。

## [2026-07-30 22:59:00 +08:00]

### Added
- **失败自动重试**：对超时、限流和网络/请求错误的单包检索自动重试一次，并在检索日志中记录重试次数；真实未找到结果不重复请求。

### Tests
- **自动重试回归验证**：前端 `npm test -- --run` 通过 127 项，`npm run build` 通过，Rust `cargo test` 通过 180 项。

## [2026-07-30 22:56:00 +08:00]

### Added
- **检索任务暂停/继续**：新增任务级暂停与继续命令，搜索调度在批次边界响应暂停状态。
- **单包取消检索**：新增按任务和包名取消单个检索项的命令与报告页操作按钮，不影响同批其他包。

### Tests
- **任务控制回归验证**：前端 `npm test -- --run` 通过 127 项，`npm run build` 通过，Rust `cargo test` 通过 180 项。

## [2026-07-30 22:44:00 +08:00]

### Added
- **结果增强**：报告页支持按指定版本生成 CRAN/GitHub 安装命令，显示请求版本与实际版本差异，并展示来源可信度。
- **批量选择增强**：批量选择使用包名、请求版本、来源和仓库组成的结果身份键，避免同名不同版本结果互相覆盖。
- **报告导出增强**：CSV、JSON、Markdown 导出包含请求版本、实际版本和来源可信度字段。

### Tests
- **功能回归验证**：前端 `npm test -- --run` 通过 126 项，`npm run build` 通过，Rust `cargo test` 通过 178 项。

## [2026-07-30 16:36:00 +08:00]

### Fixed
- **依赖图状态一致性**：切换检索结果或依赖图后重置节点选择、悬停节点和反向依赖查询状态，避免报告侧栏显示上一轮图谱数据。

### Tests
- **第五轮回归验证**：前端 `npm test -- --run` 通过 125 项，`npm run build` 通过，Rust `cargo test` 通过 178 项。

## [2026-07-30 16:25:00 +08:00]

### Fixed
- **依赖图状态重置**：切换检索结果或依赖图后清除旧节点选择、悬停状态和反向依赖结果，避免侧栏继续显示上一轮报告内容。

### Tests
- **第五轮回归验证**：补充依赖图状态切换逻辑，完成前端和 Rust 全量验证。

## [2026-07-30 16:14:00 +08:00]

### Fixed
- **报告失败结果去重**：失败计数、缓存命中统计、复制未找到包名、全部失败重试和异常重试统一按大小写不敏感包名去重，避免同一包重复统计或重复提交重试。

### Tests
- **第四轮回归验证**：前端 `npm test -- --run` 通过 125 项，`npm run build` 通过，Rust `cargo test` 通过 178 项。

## [2026-07-30 16:20:00 +08:00]

### Fixed
- **报告失败项去重**：失败重试和失败分类现在按大小写不敏感的包名去重，避免同一包因来源返回大小写差异而被重复重试或统计。

### Tests
- **第四轮回归验证**：新增报告页大小写差异包名去重测试。

## [2026-07-30 16:11:00 +08:00]

### Fixed
- **离线缓存版本一致性**：脚本生成和启动离线结果回退路径现在复用指定版本兼容判断，避免离线状态重新使用错误版本缓存。
- **启动缓存回写竞态**：异步加载启动缓存时校验输入内容仍未变化，避免旧输入缓存覆盖用户新输入或新检索结果。

### Tests
- **第三轮回归验证**：App 测试 11 项通过，前端 `npm run build` 通过，Rust `cargo test` 通过 178 项。

## [2026-07-30 16:03:00 +08:00]

### Fixed
- **检索结果版本隔离**：前端结果身份键加入请求版本，避免同一包的不同版本结果被错误合并。
- **自定义分隔符一致性**：输入统计、来源类型判断和浏览器批量搜索统一使用已保存的自定义分隔符，避免界面统计与后端实际解析结果不一致。

### Tests
- **第二轮回归验证**：前端 `npm test -- --run` 通过 124 项，`npm run build` 通过，Rust `cargo test` 通过 177 项。

## [2026-07-30 00:16:00 +08:00]

### Fixed
- **mod_UI 缓存一致性**：指定版本不再无条件复用不匹配的搜索缓存；依赖缓存改为按包名、来源和仓库隔离，并校验缓存版本。
- **检索事件时序**：启动检索前等待日志与进度事件监听完成，避免挂载初期丢失流式结果。
- **设置持久化**：保存请求进行期间的新修改会合并为最新快照并在前一请求结束后自动保存。

### Tests
- **回归验证**：前端 `npm test -- --run` 通过 122 项，`npm run build` 通过，Rust `cargo test` 通过 177 项。

## [2026-07-29 23:58:00 +08:00]

### Audited
- **mod_UI 逻辑审核**：完成 React/Tauri/Rust 输入解析、检索事件、缓存、依赖解析、设置持久化、历史记录和脚本生成链路检查，确认缓存键语义、事件监听启动竞态和设置保存并发行为存在待修复问题。

### Tests
- **审核验证**：前端 `npm test -- --run` 通过 120 项，前端 `npm run build` 通过，Rust `cargo test` 通过 176 项。

## [2026-07-29 23:30:00 +08:00]

### Changed
- **mod_UI 工程规范**：补充前端输入链路、Tauri/Rust 测试、HTTP/HTTPS 归档 URL、一致性校验、构建发布和敏感文件管理规则。
- **AGENTS.md 版本控制**：移除 `.gitignore` 对 `AGENTS.md` 的忽略，确保项目协作规则可被提交和同步。

### Tests
- **配置变更校验**：完成 `.gitignore` 与项目规则文件差异检查；代码验证沿用本轮前端 120 项和 Rust 176 项通过结果。

## [2026-07-29 00:50:00 +08:00]

### Fixed
- **过滤规则编辑保真**：分隔符、注释字符和排除关键词输入现在保留用户正在编辑的尾随空格，避免受控组件即时清洗导致输入光标和编辑内容跳变；保存时仍由规则归一化逻辑清理空项。

### Tests
- **过滤字段回归验证**：新增分隔符、注释字符和排除关键词尾随空格保留测试。

## [2026-07-29 00:40:00 +08:00]

### Fixed
- **输入路径一致性**：统一前端对 HTTP/HTTPS 归档 URL 的识别，修复本地 HTTP URL 在输入统计、去重和智能建议中被误判为普通文本的问题。
- **过滤规则多行编辑**：修复自定义排除正则输入框按 Enter 后立即删除空行，导致无法连续编辑多条规则的问题；空规则由保存时统一清理。

### Tests
- **输入审查回归验证**：新增 HTTP URL 去重、输入分类和多行规则输入相关验证。

## [2026-07-29 00:30:00 +08:00]

### Fixed
- **输入状态保留换行**：修复手动输入经过 `acceptInputValue` 后无条件清除末尾换行，导致输入框无法连续录入第二行包名的问题；剪贴板和文件导入仍会清理末尾空行。

### Tests
- **受控输入链路回归验证**：新增 `App` 级测试，验证内网归档 URL 后可以继续输入第二个包名。

## [2026-07-29 00:20:00 +08:00]

### Fixed
- **包列表多行输入**：输入框显式处理普通 Enter，保留选区并写入换行，避免多行输入被外层快捷键或事件链吞掉；Ctrl/Command+Enter 仍用于开始检索。

### Tests
- **多行输入回归验证**：新增工作台输入框按 Enter 创建下一行的前端交互测试。

## [2026-07-29 00:10:00 +08:00]

### Fixed
- **本地 HTTP 归档自动路由**：修复 HTTP R 包归档 URL 已通过输入校验但生成阶段未识别为归档，错误降级为 `install.packages()` 的问题；现在自动模式生成 `remotes::install_url()`。

### Tests
- **本地归档路由回归验证**：新增 `scTenifoldNet` 内网 HTTP 归档 URL 的自动脚本生成测试。

## [2026-07-29 00:00:00 +08:00]

### Fixed
- **本地 R 包归档 URL**：安装归档输入不再强制要求 HTTPS，允许使用带显式端口的 HTTP 内网地址，例如 `http://192.168.5.250:8011/...tar.gz`。

### Tests
- **安装 URL 回归验证**：新增本地 HTTP 归档 URL 解析测试，并保留查询参数和片段拒绝测试。

## [2026-07-16 22:35:00 +08:00]

### Changed
- **Archive/GitHub 决策可解释性**：生成脚本时新增决策注释，明确展示 Archive 版本、GitHub 版本、主版本差、当前阈值和最终选择原因。

### Tests
- **决策注释回归验证**：补充 Archive 保留与 GitHub 覆盖两种场景的脚本注释断言，并通过 Rust、前端和 Tauri 完整构建验证。

## [2026-07-16 22:20:00 +08:00]

### Added
- **Archive 与 GitHub 版本差策略**：新增 `archiveGithubMajorGap` 配置，默认值为 1；优先使用 CRAN Archive，当 GitHub 主版本号比 Archive 主版本号至少高出该阈值时自动改用 GitHub。

### Changed
- **策略参数外显**：设置页“检索策略”中新增“Archive 转 GitHub 主版本差阈值”，允许在 0 到 10 之间明确调整，避免自动路由规则黑盒化。

### Tests
- **版本差回归验证**：补充 GitHub 版本接近时继续使用 Archive、GitHub 主版本明显更高时改用 GitHub 的后端测试，并补充前端设置清洗和设置页回调测试。

## [2026-07-16 12:35:00 +08:00]

### Fixed
- **Archive 结果优先级闭环**：修复 CRAN Archive 已命中但进度结果发给前端前被降级，导致最终脚本仍选择 GitHub 的问题。

### Changed
- **CRAN Archive 可信校验**：进度事件清洗允许安全的 `https://cran.r-project.org/src/contrib/Archive/...tar.gz` 作为可信 CRAN repository，Archive 结果可与 GitHub 结果共同参与自动路由，并优先作为实际归档安装结果。

### Tests
- **Archive 与 GitHub 并存回归验证**：补充 Archive tarball 进度清洗测试，以及 `fastshap` 同时存在 Archive 和 GitHub 结果时优先生成 `remotes::install_url()` 的测试。

## [2026-07-16 12:20:00 +08:00]

### Fixed
- **CRAN Archive 下架包安装命令**：修复 `fastshap` 等主路径下架但 Archive 存在的包被误生成为 `install.packages()` 的问题，Archive 命中结果现在携带明确的 `.tar.gz` 地址并生成 `remotes::install_url()`。

### Changed
- **Archive 结果语义增强**：CRAN Archive 检索结果的 `repository` 从模糊标记升级为实际 tarball URL，脚本生成端兼容旧 `archive` 标记并优先使用明确 URL。

### Tests
- **Archive 回归验证**：补充 `fastshap_0.1.1.tar.gz` 检索与脚本生成测试，并通过 Rust、前端和 Tauri 完整构建验证。

## [2026-07-16 11:55:00 +08:00]

### Fixed
- **检索报告日志流式显示**：包内部检索日志改为在生成时立即通过 `search-log-batch` 事件发送，避免报告页等到检索完成后一次性吐出全部日志。

### Changed
- **最终响应日志去重**：前端合并 `start_search` 最终响应时只补齐未通过事件到达的尾部日志，避免已流式显示的日志在完成时重复追加。

### Tests
- **日志流式回归验证**：补充前端最终响应日志合并测试和后端上下文日志写入测试，并执行前端、Rust 与 Tauri 构建验证。

## [2026-07-16 09:55:00 +08:00]

### Added
- **搜索并发上限显式配置**：设置页新增“搜索并发上限”，允许在 1 到 12 之间调整，默认保持 6，避免批量搜索调度参数黑盒化。

### Changed
- **后端搜索调度参数化**：后端搜索批次大小改为读取 `settings.searchConcurrency`，启动日志同步展示当前最大并发。

### Tests
- **并发配置回归验证**：补充前端设置页、公共设置清洗和后端设置归一化测试，并执行完整构建验证。

## [2026-07-16 09:35:00 +08:00]

### Added
- **搜索结果阶段字段**：后端 `SearchResult` 新增结构化 `stage` 字段，缓存命中结果标记为 `cacheHit`，普通终态结果标记为 `final`，为后续队列、检索中和重试阶段展示预留稳定接口。

### Changed
- **任务摘要缓存判断**：报告页缓存命中统计改为读取结构化 `stage` 字段，不再依赖 `message` 文本包含“缓存命中”。

### Tests
- **阶段字段回归验证**：补充前端阶段字段清洗测试，并执行 Rust 编译检查。

## [2026-07-16 09:10:00 +08:00]

### Added
- **报告页任务摘要**：检索报告页新增任务摘要，集中展示已返回包数、验证率、缓存命中、失败合计、超时、限流、耗时和下一步建议。

### Tests
- **任务摘要回归验证**：补充报告页缓存命中、限流建议和耗时展示测试，并通过 `npm test -- ReportView.test.tsx` 与 `npm run build`。

## [2026-07-16 00:05:00 +08:00]

### Added
- **搜索计划预览**：工作台新增搜索计划预览，按输入来源估算 CRAN/Bioc、GitHub、URL 分布、预计请求量、搜索强度和建议策略。

### Tests
- **搜索计划回归验证**：补充搜索计划纯函数测试与工作台渲染测试，并通过 `npm test -- WorkspaceView.test.tsx utils.test.ts` 与 `npm run build`。

## [2026-07-15 23:25:00 +08:00]

### Docs
- **搜索量扩展与智能化优化方案**：新增 `报告\ai_docs\方案\2026-07-15_方案_搜索量扩展与智能化优化.md`，梳理批量搜索计划器、来源感知并发、强弱缓存、失败重试策略和大批量性能基准。

## [2026-07-15 23:15:00 +08:00]

### Fixed
- **应用更新代理闭环**：检查更新与下载安装更新时复用网络设置中的代理，并增加 20 秒超时，避免 GitHub 更新清单在代理环境下仍直连失败。
- **更新失败提示闭环**：将 `error sending request` 等网络错误转换为可操作提示，明确建议检查 GitHub 网络、配置代理或手动前往 GitHub Releases 下载安装包。

### Tests
- **更新链路回归验证**：补充更新清单网络失败提示与代理参数传递测试，并通过 `npm test -- App.test.tsx` 与 `npm run build`。

## [2026-07-15 23:05:00 +08:00]

### Added
- **检索失败分类重试**：报告页新增失败分类摘要，按未找到、超时、限流和错误分别展示数量，并支持按类别回填重试。

### Changed
- **失败重试文案校准**：将报告页原“重试未找到”按钮调整为“重试全部失败”，避免按钮实际重试所有失败包时造成语义误导。

### Tests
- **报告页回归验证**：补充失败分类摘要与按类别重试测试，并通过 `npm test -- ReportView.test.tsx` 与 `npm run build`。

## [2026-07-15 00:00:00 +08:00]

### Docs
- **mod_UI 后续优化分析**：结合当前源码、近期审核/分析/方案文档和闭环记录，新增 `报告\ai_docs\分析\2026-07-15_分析_mod_UI后续优化内容.md`，明确后续优化重点为检索可解释性、失败重试、报告页拆分、发布 dry-run 和大数据量性能基准。

## [2026-07-12 23:56:00 +08:00]

### Fixed
- **包结果缓存开关白屏闭环**：缓存开关即时保存改为延后到当前 UI 状态更新之后执行，避免设置页状态竞争触发白屏。

### Changed
- **网络设置分类菜单**：设置页新增类型菜单，将网络连接、检索策略、缓存、输入过滤、界面系统和配置备份拆分展示。

### Tests
- **设置页回归验证**：补充缓存开关回归测试，并通过 `npm test -- SettingsView.test.tsx` 与 `npm run build`。
- **设置保存链路回归验证**：补充设置页策略开关保存完整快照测试，并通过 `npm test -- App.test.tsx SettingsView.test.tsx useSettings.test.ts`。

## [2026-07-12 09:20:00 +08:00]

### Fixed
- **设置即时保存状态竞争闭环**：统一策略、缓存、依赖、镜像和智能建议的设置更新保存链路，保存时使用完整最新设置快照，避免同类状态竞争问题。
- **镜像选择持久化闭环**：CRAN 镜像列表选择改为即时保存，避免只更新界面但未写入后端配置。

### Tests
- **设置链路回归验证**：补充设置页策略开关保存完整快照测试，并通过 `npm test -- App.test.tsx SettingsView.test.tsx useSettings.test.ts` 与 `npm run build`。

## [2026-07-12 00:00:00 +08:00]

### Fixed
- **历史日期显示闭环**：修复命令历史中毫秒时间戳字符串被 `Date` 误解析导致的 `Invalid Date`，并补齐按时间倒序排序。
- **工作台提示渲染闭环**：修复粘贴提示在智能建议列表内重复渲染的问题。
- **策略设置持久化闭环**：工作台中的条件安装、安装依赖、同步远程版本、全量检索，以及依赖深度/节点数设置改为即时持久化。
- **设置加载同步闭环**：设置页加载完成后再同步工作台默认策略，避免默认值阶段覆盖或跳过后端设置。
- **配置导入校验闭环**：导入配置时裁剪数值范围、过滤非法策略和正则，避免异常 JSON 直接污染界面状态。
- **更新提示交互闭环**：应用更新安装完成后改为状态栏提示，不再弹出阻塞式 `window.alert`。
- **更新状态展示闭环**：将更新流程拆分为检查中、发现更新、下载中、安装中、待重启、已是最新和失败状态，并在设置页展示当前版本与目标版本。
- **设置页防白屏闭环**：新增全局渲染错误兜底，设置页运行时异常时显示可恢复错误页而非纯白屏。
- **缓存设置持久化闭环**：包结果缓存开关和最大缓存条数改为即时保存，避免设置页状态与后端配置漂移。
- **更新错误定位闭环**：将 Tauri updater 的 `valid release JSON` 泛化错误转换为“Release 缺少 latest.json 自动更新清单”的明确提示。

### Changed
- **历史记录容量文案同步**：将命令历史保留上限文案从 100 条同步为实际的 10000 条。

### Tests
- **配置导入回归测试**：新增设置导入测试，覆盖非法字段过滤、数值范围裁剪和合法字体配置保留。
- **更新状态展示测试**：新增设置页测试，覆盖当前版本、目标版本和待重启状态展示。

### Docs
- **更新链路优化分析**：新增 `报告\ai_docs\分析\2026-07-12_分析_软件更新链路优化.md`，梳理 Tauri updater、GitHub Release 清单、安装完成重启和诊断信息的闭环缺口。

## [2026-07-11 00:00:00 +08:00]

### Added
- **诊断输出增强**：扩展了 `export_diagnostics` 功能，在导出的诊断 JSON 文件中加入 `search_summary`（搜索摘要：包含包总数、验证数、缺失数、异常数、耗时）、`failed_categories`（失败分类：按超时、被限流、未找到、其他错误分类）和 `update_status`（应用更新状态）字段。
- **项目闭环检查分析**：新增 `报告\ai_docs\分析\2026-07-11_分析_RLinks项目闭环检查.md`，覆盖主应用结构、测试体系、构建发布链路、运行诊断和后续闭环行动。
- **项目闭环复查分析**：新增 `报告\ai_docs\分析\2026-07-11_分析_RLinks闭环复查.md`，复核 `报告`、`mod_UI`、`release`、`scratch` 与变更记录的闭环状态。
- **闭环问题优化总结**：新增 `报告\ai_docs\总结\2026-07-11_总结_RLinks闭环问题优化.md`，记录外部复查问题的修复范围、验证结果和后续行动。
- **依赖解析回归测试**：新增 Bioconductor `PACKAGES` 条目提取和共享依赖 root 合并测试，覆盖依赖图关键闭环逻辑。
- **Markdown 表格输入测试**：新增 Markdown 包名/来源表格解析测试，覆盖从第一列提取包名和第二列来源提示的复制粘贴场景。
- **Markdown 表格展示测试**：新增前端输入展示归一化测试，覆盖粘贴 Markdown 包名表格后自动转为逐行包名。
- **Markdown 表格空行测试**：新增 Markdown 表格尾部空行归一化测试，确保复制源携带空白行时不会污染输入列表。
- **输入尾部空行测试**：新增通用尾部空白行裁剪测试，覆盖手动输入与粘贴后的空行清理。
- **常用策略持久化测试**：新增常用策略保存测试和后端策略字段规范化测试，覆盖关闭应用后重新加载的设置链路。

### Changed
- **历史文档整理**：整理了 `报告\ai_docs\` 根目录下的历史 markdown 文件，并根据文件类型将其归类至 `报告`, `方案`, `分析`, `审核`, `总结`, `排查`, `评审`, `调研` 等子目录。
- **Release 清单校验前置**：将 `latest.json` 校验移动到附加资产上传之前，并校验版本号、下载 URL 和签名字段，避免异常更新清单被上传后才失败。
- **Release 草稿发布闭环**：Release 工作流先创建草稿发布，待更新清单校验与附加资产上传完成后再发布正式 Release，避免未校验资产对用户可见。
- **前端状态闭环**：工作台清空/去重快捷键统一走 `acceptInputValue`，设置保存改为基于最新快照，恢复默认与导入配置改为一次性替换并保存，清除 Token 后同步依赖解析字段。
- **Markdown 表格输入兼容**：后端输入解析支持直接粘贴 Markdown 表格，自动跳过表头和分隔线，仅提取第一列包名，并识别第二列 CRAN/Bioconductor/GitHub 来源提示。
- **输入区布局优化**：前端接收输入时会将 Markdown 表格归一化为逐行包名，避免原始表格文本和空白列撑开输入编辑器。
- **粘贴事件闭环**：输入框直接粘贴 Markdown 表格时阻止浏览器默认插入，改为一次性写入清理后的包名列表，并剔除表格尾部空白行。
- **输入与策略持久化闭环**：所有输入接收路径统一裁剪尾部空白行；常用策略变更时立即写入 `localStorage`，并在读取时过滤无效策略值。
- **常用策略设置持久化**：常用策略从 `localStorage` 迁移到后端 `settings.json`，与其它设置共用 `save_settings`/`load_settings` 持久化链路，并过滤无效或重复策略值。
- **依赖图解析闭环**：依赖解析携带 `SearchResult.repository`，GitHub DESCRIPTION 优先使用已验证仓库，Bioconductor 依赖元数据改为读取官方 `PACKAGES` 索引，并合并共享依赖的多 root 信息。
- **本地打包产物校验**：`报告\build_exe.ps1` 复制便携版前显式检查 Tauri release EXE，并在默认产物名变化时回退选择最新可执行产物。

### Tests
- **完整验证通过**：87 个前端用例全通过、TypeScript/Vite 生产构建通过、163 个 Rust 单元测试全通过、Clippy 零警告、Rust fmt 检查通过、Git 空白错误检查通过。

## [2026-07-11 00:00:00 +08:00]

### Changed
- **发布闭环收口**：将正式打包入口 `报告\build_exe.ps1` 与 `报告\build_exe.bat` 纳入 Git 追踪范围，保留 `release\` 为本地/GitHub Release 产物目录。
- **维护分叉清理**：删除旧版无扩展名 `CHANGELOG` 与一次性剪贴板修复脚本，避免变更记录和临时脚本继续参与主线维护。
- **更新链路说明**：补充 updater 清单必须由真实签名和实际安装包生成，禁止使用占位 signature 发布。

### Tests
- **通过完整验证**：72 个前端用例全通过、TypeScript/Vite 生产构建通过、159 个 Rust 单元测试全通过、Clippy 零警告、Tauri release 构建成功并生成 MSI 与 NSIS 安装包。

## [2026-07-10 23:12:49 +08:00]

### Changed
- **修复发布链路**：统一 build_exe.ps1 和字体脚本的路径推导，补充 Github Updater 的 latest.json 清单。
- **依赖与产物同步**：同步 package-lock.json 至 0.1.9，清空 release/ 下无关陈旧 EXE。
- **一致性与规范**：全量统一前端剪贴板至 Tauri Plugin，清理乱码的文档，放开 CHANGELOG.md 的 Git 追踪。


## [2026-07-07 18:55:03 +08:00]

### Changed
- **发布版本递增**：将前端、Tauri 配置、Cargo 元数据与 Cargo 锁文件版本同步更新为 `0.1.9`，用于避开已发布的 `v0.1.8` tag 并发布新版本。
- **Rust 格式检查对齐**：执行 `cargo fmt` 归一化 Rust 源码格式，避免 main 分支 CI 的格式检查失败。

### Tests
- **通过完整验证**：72 个前端用例全通过、159 个 Rust 单元测试全通过、TypeScript 编译零错误、Clippy 零警告、Tauri release 构建成功、exe 启动验证通过。

## [2026-07-06 23:50:58 +08:00]

### Changed
- **缓存可信判断收敛**：将缓存可信规则统一到 `PackageCacheEntry::is_trusted()`，移除搜索流程与离线缓存流程中的重复判断逻辑，行为保持不变。

### Tests
- **通过完整验证**：72 个前端用例全通过、159 个 Rust 单元测试全通过、TypeScript 编译零错误、Clippy 零警告、Tauri release 构建成功、exe 启动验证通过。

## [2026-07-07 01:35:00 +08:00]

### Added
- **缓存排序回归测试**：新增 Rust 单元测试覆盖 `pkg_cache.json` 保存顺序，验证按 `cachedAt` 降序、同时间戳按包名升序且正确截断。

### Tests
- **通过完整验证**：72 个前端用例全通过、159 个 Rust 单元测试全通过、TypeScript 编译零错误、Clippy 零警告、Tauri release 构建成功、exe 启动验证通过。

## [2026-07-07 01:25:00 +08:00]

### Changed
- **缓存保存排序可重复性**：`pkg_cache.json` 保存排序在 `cachedAt` 相同的情况下追加包名 tie-breaker，避免同秒写入时受 `HashMap` 遍历顺序影响。

### Tests
- **通过完整验证**：72 用例全通过、TypeScript 编译零错误、Clippy 零警告、Tauri release 构建成功、exe 启动验证通过。

## [2026-07-07 01:15:00 +08:00]

### Changed
- **缓存保存排序性能**：保存 `pkg_cache.json` 时预解析 `cachedAt`，排序阶段复用解析结果，避免大量缓存记录时重复解析时间戳字符串。

### Tests
- **通过完整验证**：72 用例全通过、TypeScript 编译零错误、Clippy 零警告、Tauri release 构建成功、exe 启动验证通过。

## [2026-07-07 01:05:00 +08:00]

### Fixed
- **缓存保存截断稳定性**：保存 `pkg_cache.json` 时按 `cachedAt` 倒序保留最新记录，避免 `HashMap.values().take(limit)` 在容量超限时随机淘汰缓存。

### Tests
- **通过完整验证**：72 用例全通过、TypeScript 编译零错误、Clippy 零警告、Tauri release 构建成功、exe 启动验证通过。

## [2026-07-07 00:55:00 +08:00]

### Changed
- **缓存反馈按钮状态可访问性**：为结果行“赞 / 踩”按钮添加 `aria-pressed`，读屏用户可感知当前缓存反馈选中状态。

### Tests
- **通过完整验证**：72 用例全通过、TypeScript 编译零错误、Clippy 零警告、Tauri release 构建成功、exe 启动验证通过。

## [2026-07-07 00:45:00 +08:00]

### Changed
- **缓存反馈来源白名单常量化**：将结果行缓存反馈来源白名单从函数内数组改为模块级 `Set`，避免表格渲染时重复创建临时数组，行为保持不变。

### Tests
- **通过完整验证**：72 用例全通过、TypeScript 编译零错误、Clippy 零警告、Tauri release 构建成功、exe 启动验证通过。

## [2026-07-07 00:35:00 +08:00]

### Changed
- **缓存反馈可访问性**：为结果行“赞 / 踩”按钮添加 `aria-label`，读屏与键盘用户可明确知道正在反馈哪个包的缓存结果。

### Tests
- **通过完整验证**：72 用例全通过、TypeScript 编译零错误、Clippy 零警告、Tauri release 构建成功、exe 启动验证通过。

## [2026-07-07 00:25:00 +08:00]

### Changed
- **缓存反馈显示条件**：结果行“赞 / 踩”仅对后端可缓存来源显示（CRAN、Bioconductor、Bioc 历史版、GitHub、R-Forge），避免非缓存来源点击后被后端拒绝。

### Tests
- **通过完整验证**：72 用例全通过、TypeScript 编译零错误、Clippy 零警告、Tauri release 构建成功、exe 启动验证通过。

## [2026-07-07 00:15:00 +08:00]

### Changed
- **缓存阈值常量集中化**：将缓存可信阈值 `CACHE_TRUST_THRESHOLD` 移至 `models` 共享常量，移除 `search.rs` 与 `lib.rs` 的重复定义，行为保持不变。

### Tests
- **通过完整验证**：72 用例全通过、TypeScript 编译零错误、Clippy 零警告、Tauri release 构建成功、exe 启动验证通过。

## [2026-07-07 00:05:00 +08:00]

### Fixed
- **缓存反馈写入串行化**：新增后端 `CACHE_FEEDBACK_LOCK`，为 `rate_cache_result` 的缓存读写加锁，避免多个结果行同时反馈时互相覆盖 `pkg_cache.json`。

### Tests
- **通过完整验证**：72 用例全通过、TypeScript 编译零错误、Clippy 零警告、Tauri release 构建成功、exe 启动验证通过。

## [2026-07-06 23:55:00 +08:00]

### Fixed
- **缓存反馈防重复提交**：结果行“赞 / 踩”提交期间记录 pending 状态并禁用按钮，防止连续点击造成重复计票或并发写缓存。
- **提交中提示**：缓存反馈提交期间按钮 title 显示“正在提交缓存反馈”。

### Tests
- **通过完整验证**：72 用例全通过、TypeScript 编译零错误、Clippy 零警告、Tauri release 构建成功、exe 启动验证通过。

## [2026-07-06 23:45:00 +08:00]

### Fixed
- **缓存反馈时机**：检索过程中禁用结果行“赞 / 踩”按钮，避免缓存尚未最终写入时点击导致反馈失败。
- **交互提示**：搜索中点击反馈时提示“检索完成后才能反馈缓存结果”，按钮 disabled 状态增加视觉反馈。

### Tests
- **通过完整验证**：72 用例全通过、TypeScript 编译零错误、Clippy 零警告、Tauri release 构建成功、exe 启动验证通过。

## [2026-07-06 23:30:00 +08:00]

### Added
- **缓存置信度机制**：缓存记录新增 `verifiedCount`、`upVotes`、`downVotes`、`invalidated` 字段，旧缓存通过 serde default 兼容读取。
- **稳定缓存命中策略**：缓存结果需连续验证达到 3 次且未被点踩失效后，后续检索才直接使用缓存；未达阈值时标记“缓存待验证”并继续联网检索。
- **结果赞/踩反馈**：结果状态列新增“赞 / 踩”按钮；点赞提升可信度，点踩在没有点赞抵消时将缓存标记失效，后续重新联网验证。
- **缓存反馈命令**：新增 Tauri 命令 `rate_cache_result`，按包名、来源、版本、仓库和真实包名精确匹配缓存后更新反馈。

### Tests
- **通过完整验证**：72 用例全通过、TypeScript 编译零错误、Clippy 零警告、Tauri release 构建成功。

## [2026-07-06 23:05:00 +08:00]

### Changed
- **检索结果流式输出**：后端搜索循环从整批 `join_all` 后统一 emit，改为 `FuturesUnordered` 按任务完成顺序即时 emit `search-progress`。
- **前端结果合并策略**：`startSearch` 最终响应不再整包覆盖流式结果，改为 `upsertBoundedResult` 补齐合并，避免最后一次“全量抖动”。
- **流式刷新节奏**：结果事件之间增加 35ms UI 刷新间隔，缓存命中和多来源结果也能逐条显现。

### Tests
- **通过完整验证**：72 用例全通过、TypeScript 编译零错误、Clippy 零警告、Tauri release 构建成功。

## [2026-07-06 22:30:00 +08:00]

### Added
- **项目完整梳理分析文档**：新增 `报告\ai_docs\分析\2026-07-06_分析_RLinks项目完整梳理.md`，覆盖仓库结构、`mod_UI` 前端、Rust/Tauri 后端、构建发布链路、测试体系、风险评估与后续行动。

### Tests
- **文档类变更验证**：执行 Markdown 文档归档与 UTF-8 内容检查，未修改业务代码。

## [2026-07-06 21:00:00 +08:00]

### Fixed
- **CSS 优先级导致响应式失效**：`.report-layout.has-deps` 选择器优先级高于 `@media` 中的 `.report-layout`，导致 ≤1200px 时双栏不收起。已将 `.report-layout.has-deps` 纳入 media query。
- **统计卡片文字碎片化折行**：`.metric-row` 从固定 5 列改为 `repeat(auto-fit, minmax(135px, 1fr))`，标签添加 `white-space: nowrap` + 省略号。
- **操作按钮行溢出截断**：ReportView 操作按钮容器添加 `flex-wrap: wrap`。
- **表格区域高度不足**：报告面板从固定 `height: 580px` 改为 `min-height: 500px`（无上限），表格内部 `max-height: 65vh` 滚动。
- **侧边栏固定宽度**：新增 `@media (max-width: 900px)` 将侧边栏从 226px 缩窄至 180px，减小内容区内边距。

### Tests
- **通过完整验证**：72 用例全通过、TypeScript 编译零错误、Clippy 零警告、Tauri release 构建成功。

## [2026-07-06 18:35:00 +08:00]

### Added
- **R-Forge 仓库检索**：当 CRAN/Bioconductor/GitHub 均未找到包时，自动回退检索 R-Forge 仓库（`https://r-forge.r-project.org/src/contrib/PACKAGES`）。
  - 解析 DCF 格式 PACKAGES 文件提取包名和版本号。
  - 检索结果标记来源为 `r-forge`（紫色标签），仓库字段记录 `http://R-Forge.R-project.org`。
  - 智能路由模式下自动生成 `install.packages("pkg", repos = "http://R-Forge.R-project.org", ...)` 安装命令。
  - 支持 R-Forge 结果缓存、包页面跳转（`https://r-forge.r-project.org/projects/{pkg}/`）。
  - 历史命令识别 R-Forge repos URL，工具名标记为 "R-Forge"。
  - 全量检索模式同样覆盖 R-Forge。

### Tests
- **通过完整验证**：72 用例全通过、TypeScript 编译零错误、Clippy 零警告、Tauri release 构建成功。

## [2026-07-06 14:45:00 +08:00]

### Fixed
- **按钮文字竖排折行**：所有 `.button` 添加 `white-space: nowrap` + `flex-shrink: 0`，容器添加 `flex-wrap: wrap`，彻底消除"粘贴""清空""导入文件"等按钮中文竖排问题。
- **代码预览断词截断**：`.line-text` 将 `word-break: break-all` 改为 `overflow-wrap: break-word`，不再在单词中间截断（如 `FALSE` 拆为 `FALS/E`）。
- **Ctrl+↵ 拥挤**：增大 `.kbd-hint` 内边距与间距，主按钮 padding 提升至 `0 18px`。
- **左侧栏空白过大**：`.sidebar-summary` 将 `margin-top: auto` 改为 `margin-top: 18px`，消除导航与任务卡之间的空洞。
- **过滤按钮间距**：`.temp-filter-bar` gap 从 8px 提升至 10px 并启用 flex-wrap。
- **脚本工具栏比例**：移除全部内联样式，统一使用 `.script-toolbar` + `.script-toolbar-btn` CSS 类，按钮高度统一为 32px。

### Tests
- **通过完整验证**：72 用例全通过、TypeScript 编译零错误、Clippy 零警告、Tauri release 构建成功。

## [2026-07-05 00:44:00 +08:00]

### Added
- **右键菜单"复制版本号"**：结果行右键菜单新增复制版本号选项（仅当有版本号时显示）。
- **脚本面板来源统计**：脚本标题栏显示分来源命令数（`N 条 · CRAN X · Bioc Y · GitHub Z`）。
- **底部统计选中数**：结果表格底部统计行在有选中项时追加显示 `已选中 N`（主题色高亮）。

### Tests
- **通过完整验证**：72 用例全通过、TypeScript 编译零错误、Clippy 零警告、Tauri release 构建成功、exe 启动验证通过。

## [2026-07-05 00:40:00 +08:00]

### Added
- **检索进度文字**：进度条旁显示实时完成数（`已检索 N / M 个包`）。
- **状态栏变更脉冲**：状态消息更新时触发 0.6s 主题色闪烁动画，视觉提示状态变化。
- **结果表格底部统计行**：表格底部固定显示当前筛选集的汇总（共 N 条 · 已验证 N · 未找到 N · 异常 N）。

### Tests
- **通过完整验证**：72 用例全通过、TypeScript 编译零错误、Clippy 零警告、Tauri release 构建成功、exe 启动验证通过。

## [2026-07-05 00:34:00 +08:00]

### Added
- **报告页包名 Alt+Click 搜索定位**：按住 Alt 点击包名即填入搜索框快速筛选该包。
- **报告页日志级别色区分**：日志行根据内容自动着色——错误/失败/异常红色、警告/超时橙色、成功/已验证绿色。
- **设置页字号实时预览**：字号滑块下方新增预览文字框，拖动滑块即时看到实际字号效果。

### Tests
- **通过完整验证**：72 用例全通过、TypeScript 编译零错误、Clippy 零警告、Tauri release 构建成功、exe 启动验证通过。

## [2026-07-05 00:28:00 +08:00]

### Added
- **报告页"选中→R向量"按钮**：选中包后可将选中包名一键复制为 `c("pkg1", "pkg2")` 格式。
- **结果表格 Shift+Click 范围选择**：先勾选一行，再 Shift+点击另一行，自动选中两行之间的所有结果。
- **结果表格 max-height 滚动**：结果区域限制最大高度 65vh，超出时内部滚动，表头 sticky 固定。

### Fixed
- **恢复默认按钮主题值**：从无效的 `"light"` 修正为 `"office"`（商务办公蓝）。

### Tests
- **通过完整验证**：72 用例全通过、TypeScript 编译零错误、Clippy 零警告、Tauri release 构建成功、exe 启动验证通过。

## [2026-07-05 00:20:00 +08:00]

### Added
- **报告页"反选"按钮**：工具栏新增反选按钮，一键反转当前可见结果的选中状态。
- **报告页已验证率百分比**：面板标题栏 meta 显示验证率（如 `已完成 · 2.3s · 验证率 85%`）。
- **全局 Ctrl+F 搜索聚焦**：在报告页或历史页按 Ctrl+F 自动聚焦对应搜索框并全选文本，侧边栏速查表已更新。

### Tests
- **通过完整验证**：72 用例全通过、TypeScript 编译零错误、Clippy 零警告、Tauri release 构建成功、exe 启动验证通过。

## [2026-07-05 00:14:00 +08:00]

### Added
- **工作台清理增强**：清理按钮现在额外去除每行行尾的分号、逗号和多余空白字符。
- **报告页状态标签点击筛选**：结果行中的状态标签（已验证/未找到/超时/频率限制/异常）可点击切换对应筛选，hover 有缩放动效。
- **历史记录搜索框清除按钮**：搜索框有内容时显示圆形 ✕ 清除按钮。

### Tests
- **通过完整验证**：72 用例全通过、TypeScript 编译零错误、Clippy 零警告、Tauri release 构建成功、exe 启动验证通过。

## [2026-07-05 00:08:00 +08:00]

### Added
- **报告页搜索框清除按钮**：结果搜索框和日志搜索框在有内容时显示圆形 ✕ 清除按钮，hover 主题色高亮。
- **工作台字母排序按钮**：工具栏新增 A-Z 排序按钮，按字母顺序排列包名（保留注释行位置）。
- **设置页缓存容量精确数值**：进度条标签显示具体条数（如 `1000 / 10000 条 · 标准容量`）。

### Tests
- **通过完整验证**：72 用例全通过、TypeScript 编译零错误、Clippy 零警告、Tauri release 构建成功、exe 启动验证通过。

## [2026-07-05 00:02:00 +08:00]

### Added
- **报告页导出 Markdown 报告**：一键导出格式化 Markdown 文件，含统计摘要、已验证表格、未找到/异常列表，可直接用于文档或 Issue。
- **历史记录双击应用**：历史条目双击即触回填到工作台输入框，等效于点击"应用"按钮。
- **依赖图节点双击复制包名**：依赖图中节点双击复制包名到剪贴板（单击仍为查看详情）。

### Tests
- **通过完整验证**：72 用例全通过、TypeScript 编译零错误、Clippy 零警告、Tauri release 构建成功、exe 启动验证通过。

## [2026-07-04 23:58:00 +08:00]

### Added
- **报告页状态色标图例**：结果表格上方新增紧凑图例条（已验证/未找到/超时/频率限制/异常），圆点配色与状态标签一致。
- **工作台 Ctrl+D 去重快捷键**：全局快捷键一键去除输入框中的重复包名，侧边栏速查表已更新。
- **报告页结果行序号列**：表格新增 `#` 序号列（28px），支持隐藏版本/仓库列时布局自适应。

### Tests
- **通过完整验证**：72 用例全通过、TypeScript 编译零错误、Clippy 零警告、Tauri release 构建成功、exe 启动验证通过。

## [2026-07-04 23:52:00 +08:00]

### Added
- **工作台重复包名一键去重**：输入统计栏中重复计数标签变为可点击按钮，点击即调用 `dedupePackageInput` 去重。
- **报告页右键菜单"展开/收起详情"**：右键菜单新增菜单项，根据当前展开状态显示"展开详情"或"收起详情"。
- **报告页日志行点击复制**：日志面板中每行可点击复制到剪贴板，hover 时显示主题色背景高亮。

### Tests
- **通过完整验证**：72 用例全通过、TypeScript 编译零错误、Clippy 零警告、Tauri release 构建成功、exe 启动验证通过。

## [2026-07-04 23:46:00 +08:00]

### Added
- **报告页 Space 键展开/收起**：结果行键盘导航时按空格键切换选中行的详情面板展开状态（Enter 仍为复制）。
- **工作台文件加载提示**：拖放或选择文件后显示绿色提示条，包含文件名和字符数，4 秒后自动消失。
- **历史记录日期分组分隔线**：按日期自动分组渲染，组间显示中文日期分隔标题（如"2026年7月4日"）。

### Tests
- **通过完整验证**：72 用例全通过、TypeScript 编译零错误、Clippy 零警告、Tauri release 构建成功、exe 启动验证通过。

## [2026-07-04 23:39:00 +08:00]

### Added
- **报告页 Esc 关闭右键菜单**：右键菜单弹出后按 Escape 即可关闭。
- **工作台输入框实时行数/字符数**：输入统计标签栏新增行数（非空行）和字符总数，随时掌握输入规模。
- **设置页"恢复默认"按钮**：一键恢复全部设置（策略/镜像/过滤规则/主题/字号）为出厂默认值（保留 GitHub Token），二次确认防误操作。

### Tests
- **通过完整验证**：72 用例全通过、TypeScript 编译零错误、Clippy 零警告、Tauri release 构建成功、exe 启动验证通过。

## [2026-07-04 23:31:00 +08:00]

### Added
- **报告页导出 CSV**：一键导出全部结果为 CSV 文件（含 BOM 头兼容 Excel），列：包名/来源/版本/仓库/状态。
- **工作台 R 脚本智能粘贴**：粘贴 `install.packages("xxx")` / `BiocManager::install("xxx")` / `remotes::install_github("owner/repo")` 格式的 R 代码时，自动拦截并提取包名填充输入框，显示绿色提示条。
- **报告页仓库地址点击打开**：仓库列单元格可点击打开对应来源网页，hover 显示主题色下划线。

### Tests
- **通过完整验证**：72 用例全通过、TypeScript 编译零错误、Clippy 零警告、Tauri release 构建成功、exe 启动验证通过。

## [2026-07-04 23:20:00 +08:00]

### Added
- **报告页全部展开/全部收起**：工具栏新增按钮一键展开或收起所有结果行详情面板，`expandedRow` 升级为 `expandedRows: Set` 支持多行同时展开。
- **报告页版本号点击复制**：版本列单元格可点击复制版本号到剪贴板，hover 时显示下划线与主题色高亮。
- **设置页"应用最快镜像"按钮**：镜像测速完成后在结果上方显示醒目绿色提示条，一键应用最快镜像（已应用时显示 ✓ 禁用态）。

### Tests
- **通过完整验证**：72 用例全通过、TypeScript 编译零错误、Clippy 零警告、Tauri release 构建成功、exe 启动验证通过。

## [2026-07-04 23:08:00 +08:00]

### Added
- **报告页快捷选择按钮**：工具栏新增"选未找到"/"选异常"按钮，一键批量选中对应状态的包，配合"复制选中"快速导出。
- **工作台粘贴自动检测提示**：粘贴多行内容时自动检测多余空白/空行/逗号/Tab，显示提示条并提供"清理"和"忽略"按钮。
- **报告页双击展开/收起详情**：结果行双击从复制改为展开/收起详情面板，复制功能仍可通过行内按钮或 Enter 键使用。

### Changed
- 结果行 title 从"双击此行可复制安装命令"改为"双击展开详情"/"双击收起详情"。

### Tests
- **通过完整验证**：72 用例全通过、TypeScript 编译零错误、Clippy 零警告、Tauri release 构建成功、exe 启动验证通过。

## [2026-07-04 23:02:00 +08:00]

### Added
- **报告页"复制R向量"按钮**：一键复制已找到的包名为 `c("pkg1", "pkg2", ...)` 格式，可直接粘贴到 R 脚本中使用。
- **报告页列可见性切换**：版本列和仓库列可独立隐藏/显示，工具栏新增版本✓/✕、仓库✓/✕ 切换按钮，grid 布局自动调整。
- **历史记录导出 JSON**：一键导出当前筛选后的历史记录为格式化 JSON 文件（含包名/工具名/命令/创建时间）。

### Tests
- **通过完整验证**：72 用例全通过、TypeScript 编译零错误、Clippy 零警告、Tauri release 构建成功、exe 启动验证通过。

## [2026-07-04 22:55:00 +08:00]

### Added
- **报告页"复制包名"按钮**：一键复制全部已找到包名（纯文本，每行一个），便于粘贴到 R 脚本或其他工具。
- **来源标签点击筛选**：结果行中来源标签（CRAN/Bioc/GitHub）可点击，即时筛选对应来源；再次点击或点筛选提示中的 ✕ 取消。
- **筛选状态提示条**：来源筛选激活时显示带清除按钮的标签提示。

### Tests
- **通过完整验证**：72 用例全通过、TypeScript 编译零错误、Clippy 零警告、Tauri release 构建成功、exe 启动验证通过。

## [2026-07-04 22:49:00 +08:00]

### Added
- **来源分布柱状图**：metric 行新增按来源（CRAN/Bioc/GitHub）的 mini 横向柱状图，实时反映已验证包来源分布。
- **历史记录键盘导航**：↑/↓ 选中历史条目、Enter 直接应用选中记录，选中行描边高亮。

### Tests
- **通过完整验证**：72 用例全通过、TypeScript 编译零错误、Clippy 零警告、Tauri release 构建成功、exe 启动验证通过。

## [2026-07-04 22:42:00 +08:00]

### Added
- **日志面板自动换行开关**：日志标题栏新增"换行"checkbox，开启后长行自动折行显示。
- **脚本面板折叠/展开**：脚本预览面板右上角 ▾ 按钮一键折叠/展开脚本内容，折叠时仅显示命令计数。
- **镜像测速自动排序**：测速结果按延迟升序排列（成功的在前，失败的在后），最快镜像始终在顶部。

### Tests
- **通过完整验证**：72 用例全通过、TypeScript 编译零错误、Clippy 零警告、Tauri release 构建成功、exe 启动验证通过。

## [2026-07-04 22:35:00 +08:00]

### Added
- **结果表格批量选择**：每行 checkbox + 表头全选，选中后一键复制全部选中包的安装命令。
- **工作台"清理"按钮**：去除行首尾空白、合并多余空格、移除连续空行。
- **结果表紧凑模式**：搜索栏旁 toggle 开关，切换为更小行高/字号/间距以浏览大量结果。

### Tests
- **通过完整验证**：72 用例全通过、TypeScript 编译零错误、Clippy 零警告、Tauri release 构建成功、exe 启动验证通过。

## [2026-07-04 22:27:00 +08:00]

### Added
- **策略抽屉 Esc 关闭**：工作台安装策略弹窗支持 Escape 键关闭。
- **历史记录"复制全部"按钮**：一键复制当前筛选结果的全部命令到剪贴板。

### Tests
- **通过完整验证**：72 用例全通过、TypeScript 编译零错误、Clippy 零警告、Tauri release 构建成功、exe 启动验证通过。

## [2026-07-04 22:23:00 +08:00]

### Added
- **结果行展开详情面板**：每行右侧 ▾ 按钮展开详情（安装命令/规范名称/仓库地址/检索状态），带主题色左边框。
- **脚本"复制行号"开关**：脚本面板新增 checkbox，开启后复制脚本自动添加行号前缀。
- **侧边栏快捷键速查表**：侧边栏底部可折叠 `<details>` 速查表，列出全部快捷键。

### Tests
- **通过完整验证**：72 用例全通过、TypeScript 编译零错误、Clippy 零警告、Tauri release 构建成功、exe 启动验证通过。

## [2026-07-04 22:15:00 +08:00]

### Added
- **设置页配置导出/导入**：一键导出全部配置（策略/缓存/主题/字号/过滤规则）为 JSON 文件，支持从文件导入恢复。
- **报告页"重试异常"按钮**：一键将超时/频率限制/检索异常的包回填到输入框重试。
- **工作台输入统计标签栏**：输入框下方实时显示来源分类计数（CRAN/Bioc、GitHub、URL、重复数）。

### Tests
- **通过完整验证**：72 用例全通过、TypeScript 编译零错误、Clippy 零警告、Tauri release 构建成功、exe 启动验证通过。

## [2026-07-04 22:08:00 +08:00]

### Added
- **Ctrl+1/2/3/4 视图切换**：全局快捷键一键切换工作台/报告/历史/设置，侧边栏按钮 title 显示快捷键提示。
- **报告页检索进度动画条**：检索期间面板顶部显示滑动渐变动画条，完成后自动消失。
- **历史记录批量选择删除**：每条记录前增加 checkbox，支持全选+批量删除选中项，选中行高亮。

### Tests
- **通过完整验证**：72 用例全通过、TypeScript 编译零错误、Clippy 零警告、Tauri release 构建成功、exe 启动验证通过。

## [2026-07-04 22:03:00 +08:00]

### Added
- **报告页"复制 JSON"按钮**：一键将全部结果导出为格式化 JSON（含时间、耗时、包名/来源/版本/状态/安装命令）。
- **脚本面板 R 语法高亮**：注释（绿斜体）、字符串（橙）、关键词（紫粗）、函数名（蓝）、数字（浅绿）五色着色。
- **主题切换全局过渡动画**：面板/按钮/输入框/行/卡片在切换主题时 250ms 平滑过渡。

### Tests
- **通过完整验证**：72 用例全通过、TypeScript 编译零错误、Clippy 零警告、Tauri release 构建成功、exe 启动验证通过。

## [2026-07-04 21:58:00 +08:00]

### Added
- **日志面板实时搜索过滤**：日志标题栏新增搜索框，输入关键词实时过滤日志行，无匹配时显示空状态提示。
- **工作台输入框行号显示**：textarea 左侧添加行号 gutter，滚动同步，灰色不可选中样式。

### Tests
- **通过完整验证**：72 用例全通过、TypeScript 编译零错误、Clippy 零警告、Tauri release 构建成功、exe 启动验证通过。

## [2026-07-04 21:52:00 +08:00]

### Added
- **结果统计 mini 环形饼图**：metric 行右侧新增 SVG 环形图，实时显示已验证/未找到/异常占比，中心显示已验证百分比。
- **历史记录时间戳**：每条历史记录显示生成时间（MM/DD HH:mm）。
- **缓存容量可视化进度条**：设置页最大缓存条数下方添加渐变进度条+容量等级标签。

### Tests
- **通过完整验证**：72 用例全通过、TypeScript 编译零错误、Clippy 零警告、Tauri release 构建成功、exe 启动验证通过。

## [2026-07-04 21:47:00 +08:00]

### Added
- **结果表格键盘导航**：↑/↓ 选中行、Enter 复制安装命令，鼠标 hover 自动选中，选中行高亮描边。
- **输入框 Tab 缩进**：textarea 内按 Tab 插入两个空格而非切换焦点，保持光标位置。
- **依赖图节点搜索**：依赖图工具栏新增搜索框，输入包名实时高亮匹配节点、淡化无关节点。

### Tests
- **通过完整验证**：72 用例全通过、TypeScript 编译零错误、Clippy 零警告、Tauri release 构建成功、exe 启动验证通过。

## [2026-07-04 21:40:00 +08:00]

### Added
- **Ctrl+Shift+K 一键清空输入**：工作台快捷键 Ctrl+Shift+K 清空输入框内容。
- **报告页右键上下文菜单**：结果行右键弹出菜单（复制安装命令/打开来源网页/重试此包），点击外部或滚动自动关闭。
- **设置页界面字号滑块**：字体风格下方新增 12-20px 字号滑块，实时预览并持久化到 localStorage。
- **右键菜单 CSS**：`.ctx-menu` / `.ctx-menu-item` 圆角阴影弹出样式。

### Tests
- **通过完整验证**：72 用例全通过、TypeScript 编译零错误、Clippy 零警告、Tauri release 构建成功、exe 启动验证通过。

## [2026-07-04 21:32:00 +08:00]

### Added
- **历史记录排序切换**：历史面板新增时间/名称排序按钮，一键切换按时间倒序或包名字母排序。
- **历史记录搜索空状态**：搜索无结果时显示引导提示。
- **来源标签统一色标**：CRAN/Bioconductor/GitHub 来源标签改为 12px 加粗 rgba 背景标签，与状态色标风格一致。

### Tests
- **通过完整验证**：72 用例全通过、TypeScript 编译零错误、Clippy 零警告、Tauri release 构建成功、exe 启动验证通过。

## [2026-07-04 21:25:00 +08:00]

### Added
- **报告页"复制为脚本"按钮**：将所有已验证包生成为带注释、分来源（CRAN/Bioconductor/GitHub）的完整 R 安装脚本，自动包含依赖检测前置代码。
- **结果状态色标标签**：状态单元格改为圆角背景标签（绿=已验证、红=未找到、橙=超时），视觉更醒目。

### Tests
- **通过完整编译与启动执行验证**：`npm run test`（72 用例）、`npm run build`、`cargo clippy`（零警告）、`npm run tauri build -- --no-bundle`，release exe 启动验证通过。

## [2026-07-04 21:21:00 +08:00]

### Added
- **Alt+1/Alt+2 快捷键切换图/列表**：报告页依赖面板可用快捷键切换图谱和列表视图，按钮上显示提示。
- **镜像测速延迟色标**：测速结果用绿/黄/红色标显示延迟等级（<500ms 绿、<1500ms 黄、更慢红）。
- **镜像测速"使用此镜像"按钮**：最快镜像旁可直接点击设为当前镜像。

### Tests
- **通过完整编译与启动执行验证**：`npm run test`（72 用例）、`npm run build`、`cargo clippy`（零警告）、`npm run tauri build -- --no-bundle`，release exe 启动验证通过。

## [2026-07-04 21:15:00 +08:00]

### Added
- **结果筛选计数指示器**：搜索/筛选时在搜索框旁显示"显示 X/Y 条"，直观了解筛选范围。
- **输入面板显式"去重"按钮**：按钮显示重复数量（如"去重(3)"），无重复时自动禁用。

### Tests
- **通过完整编译与启动执行验证**：`npm run test`（72 用例）、`npm run build`、`cargo clippy`（零警告）、`npm run tauri build -- --no-bundle`，release exe 启动验证通过。

## [2026-07-04 21:09:00 +08:00]

### Added
- **结果搜索框 200ms 防抖**：避免大量结果时每次按键触发过滤，提升输入流畅度。
- **结果表格斑马纹**：偶数行浅色条纹背景，提升大量数据的行可读性。

### Tests
- **通过完整编译与启动执行验证**：`npm run test`（72 用例）、`npm run build`、`cargo clippy`（零警告）、`npm run tauri build -- --no-bundle`，release exe 启动验证通过。

## [2026-07-04 21:02:00 +08:00]

### Added
- **输入面板"示例"按钮**：一键填充 10 个常用生物信息学 R 包（含 GitHub 仓库），新用户快速体验。
- **报告页 Escape 键清除筛选**：在报告页按 Escape 一键重置筛选标签和搜索框。

### Tests
- **通过完整编译与启动执行验证**：`npm run test`（72 用例）、`npm run build`、`cargo clippy`（零警告）、`npm run tauri build -- --no-bundle`，release exe 启动验证通过。

## [2026-07-04 20:57:00 +08:00]

### Added
- **窗口标题动态更新**：标题栏实时显示检索状态（如"R Package Center — 检索中 3/10"或"— 5/10 已验证"），多窗口切换时一目了然。
- **脚本面板行号显示**：每行脚本左侧显示行号，行号不参与选中复制。

### Tests
- **通过完整编译与启动执行验证**：`npm run test`（72 用例）、`npm run build`、`cargo clippy`（零警告）、`npm run tauri build -- --no-bundle`，release exe 启动验证通过。

## [2026-07-04 20:52:00 +08:00]

### Added
- **报告页"复制摘要"按钮**：生成包含时间、耗时、包统计和分类列表的纯文本检索报告，一键复制。
- **工作台输入框自动聚焦**：切换到工作台页面时自动聚焦输入框，立即可输入。

### Tests
- **通过完整编译与启动执行验证**：`npm run test`（72 用例）、`npm run build`、`cargo clippy`（零警告）、`npm run tauri build -- --no-bundle`，release exe 启动验证通过。

## [2026-07-04 20:46:00 +08:00]

### Added
- **日志面板自动滚动**：检索日志更新时自动滚动到底部，实时追踪最新日志。
- **复制成功脉冲动画**：行复制按钮成功后绿色缩放动画反馈。

### Tests
- **通过完整编译与启动执行验证**：`npm run test`（72 用例）、`npm run build`、`cargo clippy`（零警告）、`npm run tauri build -- --no-bundle`，release exe 启动验证通过。

## [2026-07-04 20:42:00 +08:00]

### Added
- **报告页"重试未找到"按钮**：一键将所有未找到/异常的包名回填到工作台输入框，自动跳转工作台页面。
- **结果表格表头 sticky 固定**：滚动结果列表时表头始终可见，提升大量结果时的浏览体验。

### Tests
- **通过完整编译与启动执行验证**：`npm run test`（72 用例）、`npm run build`、`cargo clippy`（零警告）、`npm run tauri build -- --no-bundle`，release exe 启动验证通过。

## [2026-07-04 20:36:00 +08:00]

### Added
- **报告页"复制未找到"按钮**：一键复制所有未找到/异常的包名，便于粘贴到工作台重新检索或手动排查。
- **输入框实时字节计数**：标题栏显示当前字节/上限（如 `3/5000 项 · 42/50000B`），防止超限。

### Tests
- **通过完整编译与启动执行验证**：`npm run test`（72 用例）、`npm run build`、`cargo clippy`（零警告）、`npm run tauri build -- --no-bundle`，release exe 启动验证通过。

## [2026-07-04 20:32:00 +08:00]

### Added
- **结果行双击复制安装命令**：在结果表格行上双击即可复制该行的安装命令或包名。
- **侧边栏检索进度百分比**：检索中显示百分比（如"检索中 3/10（30%）"）。

### Tests
- **通过完整编译与启动执行验证**：`npm run test`（72 用例）、`npm run build`、`cargo clippy`（零警告）、`npm run tauri build -- --no-bundle`，release exe 启动验证通过。

## [2026-07-04 20:26:00 +08:00]

### Added
- **报告页"导出 CSV"按钮**：将全部检索结果（包名、来源、版本、仓库、状态、安装命令）导出为带 BOM 的 UTF-8 CSV 文件，兼容 Excel。
- **历史记录"清空全部"按钮**：一键清空所有历史记录，带确认弹窗防误操作。
- **检索耗时统计**：报告页标题栏显示检索耗时（如"已完成 · 3.2s"），便于性能评估。

### Tests
- **通过完整编译与启动执行验证**：`npm run test`（72 用例）、`npm run build`、`cargo clippy`（零警告）、`npm run tauri build -- --no-bundle`，release exe 启动验证通过。

## [2026-07-04 20:18:00 +08:00]

### Added
- **结果行包名可点击打开来源网页**：已验证的 CRAN/Bioconductor/GitHub 包名可点击直接打开来源页面。
- **Ctrl+S 快捷键下载脚本**：在工作台页面按 Ctrl+S 即可下载 R 脚本文件，按钮显示快捷键提示。

### Tests
- **通过完整编译与启动执行验证**：`npm run test`（72 用例）、`npm run build`、`cargo clippy`（零警告）、`npm run tauri build -- --no-bundle`，release exe 启动验证通过。

## [2026-07-04 20:14:00 +08:00]

### Added
- **输入面板"导入文件"按钮**：除拖放外，新增显式文件选择按钮，支持 `.txt` / `.csv` / `.r` 文件导入。
- **报告页空状态引导优化**：`EmptyState` 新增 `hint` 字段，无结果时显示操作指引（如"请切换到工作台输入包名并开始检索"）。

### Tests
- **通过完整编译与启动执行验证**：`npm run test`（72 用例）、`npm run build`、`cargo clippy`（零警告）、`npm run tauri build -- --no-bundle`，release exe 启动验证通过。

## [2026-07-04 20:08:00 +08:00]

### Added
- **报告页"打开来源网页"按钮**：批量打开已验证包的 CRAN/Bioconductor/GitHub 来源页面（>5 个时弹确认框）。
- **后端新增 `open_package_page` 命令**：支持 `build_package_page_url()` 和 `is_allowed_package_page_url()` 安全校验。
- **结果表格行 hover 高亮**：鼠标悬停时行背景微亮，提升数据可读性。

### Tests
- **通过完整编译与启动执行验证**：`npm run test`（72 用例）、`npm run build`、`cargo clippy`（零警告）、`npm run tauri build -- --no-bundle`，release exe 启动验证通过。

## [2026-07-04 20:02:00 +08:00]

### Added
- **报告页统计卡片可点击筛选**：点击"已验证包"/"未找到"/"异常"卡片可一键切换结果筛选，再次点击取消筛选；卡片高亮显示当前选中状态。
- **结果表格列排序**：点击"包名"/"来源"/"版本"/"状态"表头可排序（升降序切换），表头显示排序方向箭头。

### Tests
- **通过完整编译与启动执行验证**：`npm run test`（72 用例）、`npm run build`、`cargo clippy`（零警告）、`npm run tauri build -- --no-bundle`，release exe 启动验证通过。

## [2026-07-04 19:53:00 +08:00]

### Added
- **报告页"复制全部指令"按钮**：一键复制所有已验证包的安装命令（自动去重），便于直接粘贴到 R 终端执行。
- **脚本面板"下载 .R"按钮**：将生成的 R 脚本下载为 `install_packages.R` 文件，便于保存和分享。

### Tests
- **通过完整编译与启动执行验证**：`npm run test`（72 个用例）、`npm run build`、`cargo clippy`（零警告）、`npm run tauri build -- --no-bundle`，并完成 release 程序启动级执行验证。

## [2026-07-04 19:46:00 +08:00]

### Added
- **输入框拖放文件加载**：支持将 .txt / .csv / .r 文件拖放到输入框，自动读取文件内容填充包列表；拖放时输入框高亮提示。
- **输入排序按钮**：操作栏新增"排序"按钮，一键按字母序排列包名，同时保留注释行原位。

### Tests
- **通过完整编译与启动执行验证**：`npm run test`（72 个用例）、`npm run build`、`cargo clippy`（零警告）、`npm run tauri build -- --no-bundle`，并完成 release 程序启动级执行验证。

## [2026-07-04 19:42:00 +08:00]

### Added
- **报告页结果筛选栏**：检索结果表格上方新增状态筛选标签（全部/已验证/未找到/异常，含计数）和包名搜索框，支持按状态快速过滤和按包名/仓库名模糊搜索。

### Tests
- **通过完整编译与启动执行验证**：`npm run test`（72 个用例）、`npm run build`、`cargo clippy`（零警告）、`npm run tauri build -- --no-bundle`，并完成 release 程序启动级执行验证。

## [2026-07-04 19:35:00 +08:00]

### Added
- **检索进度实时显示**：侧边栏在检索中显示"检索中 X/Y"（已找到/总数），进度条同步更新。
- **策略开关持久化**：条件安装、安装依赖、同步远程版本、安装后验证四个开关持久化到 localStorage，重新打开应用后自动恢复。

### Tests
- **通过完整编译与启动执行验证**：`npm run test`（72 个用例）、`npm run build`、`cargo clippy`（零警告）、`npm run tauri build -- --no-bundle`，并完成 release 程序启动级执行验证。

## [2026-07-04 19:30:00 +08:00]

### Added
- **快捷键提示标签**：检索按钮显示 `Ctrl+↵`、复制按钮显示 `Ctrl+⇧C` 快捷键标签，提升快捷键可发现性。
- **脚本命令计数**：脚本预览面板头部显示生成的 R 命令条数（如"3 条命令"），替代静态"R Script"文字。
- **输入面板重复包计数**：输入面板标题栏在有重复包名时显示重复数量（如"3/500 项 · 1 重复"）。
- **新增工具函数**：`countScriptCommands`、`countDuplicatePackages`，含完整测试覆盖。

### Tests
- **通过完整编译与启动执行验证**：`npm run test`（72 个用例）、`npm run build`、`cargo clippy`（零警告）、`npm run tauri build -- --no-bundle`，并完成 release 程序启动级执行验证。

## [2026-07-04 19:25:00 +08:00]

### Added
- **安装策略记忆**：安装策略选择持久化到 localStorage，重新打开应用后自动恢复上次选择的策略。
- **键盘快捷键**：工作台视图支持 Ctrl+Enter 开始/停止检索、Ctrl+Shift+C 复制脚本。
- **重复包名检测去重**：输入包含重复包名时，智能建议自动提示"一键去重"，支持大小写不敏感检测并保留注释行。

### Tests
- **通过完整编译与启动执行验证**：`npm run test`（67 个用例）、`npm run build`、`cargo clippy`（零警告）、`npm run tauri build -- --no-bundle`，并完成 release 程序启动级执行验证。

## [2026-07-04 19:12:00 +08:00]

### Changed
- **优化 mod_UI 安装策略面板布局**：策略标签与"配置策略"按钮合并为同一行（flex space-between），消除底部大空隙；方法卡片改为 flex 居中布局并减小最小高度，提升视觉一致性；策略标签区自适应宽度。

### Tests
- **通过完整编译与启动执行验证**：`npm run test`（62 个用例）、`npm run build`、`cargo clippy`（零警告）、`npm run tauri build -- --no-bundle`，并完成 release 程序启动级执行验证。

## [2026-07-04 11:45:00 +08:00]

### Changed
- **mod_UI 安装策略面板直接展示常用方法卡片**：面板不再只显示选中策略摘要，而是直接渲染常用方法卡片网格（默认 4 个：智能路由、CRAN、Bioconductor、GitHub），点击即可快速切换。
- **新增面板常用策略自定义**：在配置策略抽屉中新增"面板常用策略"勾选区，可自由添加或移除每个方法到面板；选择会持久化到 localStorage，支持一键恢复默认常用。

### Tests
- **通过完整编译与启动执行验证**：`npm run test`（62 个用例）、`npm run build`、`cargo test --manifest-path .\src-tauri\Cargo.toml --locked`（158 个测试）、`cargo clippy`（零警告）、`npm run tauri build -- --no-bundle`，并完成 release 程序启动级执行验证。

## [2026-07-04 02:35:40 +08:00]

### Added
- **增强 mod_UI 混合输入智能提取**：工作台检测到 `install.packages()`、`BiocManager::install()`、`library()`、`require()` 或 `remotes::install_github()` 等 R 命令时，智能建议支持一键提取规范包名或 GitHub 仓库输入，并自动去重后替换输入框。

### Tests
- **补充混合输入提取测试与执行验证**：新增工具函数和 App 交互测试覆盖规范输入提取；通过 `npm run test`、`npm run build`、`cargo test --manifest-path .\src-tauri\Cargo.toml --locked`、`cargo clippy --manifest-path .\src-tauri\Cargo.toml --all-targets --locked -- -D warnings`、`npm run tauri build -- --no-bundle`，并完成 release 程序启动级执行验证。

## [2026-07-04 00:30:30 +08:00]

### Changed
- **优化 mod_UI 检索异常恢复建议**：检索结果包含超时或异常时，报告页优先提示“一键重试检索”，并直接复用当前输入、设置和检索入口重新发起检索；全量检索建议保留为未找到来源的后续动作。

### Tests
- **补充重试检索建议测试与完整编译验证**：新增超时/异常结果触发 `retrySearch` 建议测试；通过 npm run test、npm run build、cargo test、cargo clippy 和 npm run tauri build 验证。

## [2026-07-03 23:51:51 +08:00]

### Added
- **新增 mod_UI 检索结果恢复建议**：报告页会根据检索结果自动提示 GitHub 限流、全量检索建议和网络异常恢复动作，并支持一键打开网络设置或启用全量检索。

### Tests
- **补充检索恢复建议测试与完整编译验证**：新增 GitHub 限流、未找到全量检索建议和检索中隐藏建议测试；通过 npm run test、npm run build、cargo test、cargo clippy 和 npm run tauri build 验证。

## [2026-07-03 23:25:39 +08:00]

### Added
- **增强 mod_UI 工作台智能建议动作**：新增 Bioconductor 语义识别，检测到 BiocManager install、bioconductor 或 bioc 线索时推荐切换 Bioconductor；批量任务建议支持一键开启安装后验证。

### Tests
- **扩展智能建议测试与完整编译验证**：新增 Bioconductor 建议、批量验证建议及已开启验证去重测试；通过 npm run test、npm run build、cargo test、cargo clippy 和 npm run tauri build 验证。

## [2026-07-03 21:56:32 +08:00]

### Added
- **新增 mod_UI 工作台智能建议条**：根据输入自动识别 GitHub 仓库、归档包 URL、版本号、混合安装命令/日志和大批量任务，并在输入区下方给出可解释建议；对 GitHub 仓库和归档 URL 支持一键切换推荐安装方式。

### Tests
- **补充智能建议工具函数测试**：覆盖 GitHub 仓库、归档 URL、版本号与混合文本识别，并通过 `npm run test` 与 `npm run build` 验证。

## [2026-07-03 21:40:10 +08:00]

### Added
- **新增 mod_UI 智能化增强路线方案**：规划输入意图分析、包名联想、策略推荐、失败恢复建议、历史偏好记忆和依赖图智能分析等能力，保存至 `报告/ai_docs/方案/2026-07-03_方案_mod_UI智能化增强路线.md`。

## [2026-07-03 21:34:03 +08:00]

### Fixed
- **修复 mod_UI 安装后验证开关不生效问题**：补齐脚本生成 effect 对 `verifyInstall` 状态的依赖，点击“安装后验证”后会立即重新生成带 `appendVerify` 的安装脚本。

### Tests
- **补充安装后验证闭环测试**：新增 App 级测试覆盖开关切换后重新调用 `generate_script` 且传入 `appendVerify: true`，并通过 `npm run test` 与 `npm run build` 验证。

## [2026-07-03 21:21:33 +08:00]

### Changed
- **优化 mod_UI 报告页复制反馈与 README 可移植性**：报告页复制安装指令成功或失败时会写入顶部状态栏，替代仅在控制台输出失败；README 启动、构建和验证命令改为相对路径，并使用 `$env:USERPROFILE` 说明默认 Rust 路径。

### Tests
- **补充复制失败交互测试**：新增 App 级测试覆盖报告页复制失败状态提示，并通过 `npm run test` 与 `npm run build` 验证。

## [2026-07-03 21:11:27 +08:00]

### Added
- **新增 mod_UI 优化增强建议方案**：整理统一错误反馈、README 可移植性、组件拆分、交互测试、依赖图增强、检索体验和发布 dry-run 检查等后续迭代方向，保存至 报告/ai_docs/方案/2026-07-03_方案_mod_UI优化增强建议.md。

## [2026-07-03 21:01:20 +08:00]

### Fixed
- **修复 mod_UI Rust clippy 告警**：移除 src-tauri/src/logic.rs 测试用例中无实际效果的 ..Default::default() 结构体更新，恢复 cargo clippy --all-targets --locked -- -D warnings 通过状态。

### Added
- **新增 mod_UI 项目完整审核文档**：记录前端构建、单元测试、Rust 测试、clippy、npm 生产依赖审计、仓库忽略规则与发布配置检查结果，保存至 报告/ai_docs/审核/2026-07-03_审核_mod_UI项目完整检查.md。

## [2026-07-02 21:30:00 +08:00]

### Added
- **关闭重启后恢复输入和来源索引**：输入内容持久化到 localStorage，应用重启时自动恢复。同时新增 `load_cached_results` 后端命令，启动时从缓存文件加载已验证的来源信息（CRAN/GitHub/Bioconductor）并填充报告视图，无需重新检索。

### Changed
- **重构离线结果逻辑**：将 `generate_script` 中的缓存/历史回退逻辑提取为公共函数 `build_offline_results`，供 `load_cached_results` 复用。

## [2026-07-02 21:00:00 +08:00]

### Fixed
- **输入变更后保留已验证的来源信息**：修复用户搜索 SPATAData（GitHub 来源）后再次输入同一包名时，脚本预览错误回退为 `install.packages` 的问题。原实现在输入变更时清除全部检索结果，现改为仅清除日志、保留来源验证结果，后端 `choose_best_result` 会自动按包名精确匹配。

## [2026-07-02 20:30:00 +08:00]

### Performance
- **镜像测速改为并发执行**：`test_mirror_speed` 使用 `futures_util::join_all` 并发测试所有镜像，5 镜像最坏耗时从 40s 降至 8s。
- **反向依赖正则缓存**：`parse_reverse_dependencies` 使用 `OnceLock<Regex>` 编译一次，消除每次调用的正则编译开销。

### Fixed
- **新命令支持用户代理配置**：`test_mirror_speed` 和 `fetch_reverse_dependencies` 现读取用户 `settings.proxy` 设置，内网用户可正常使用。
- **反向依赖请求竞态修复**：前端 `fetchReverseDeps` 引入请求令牌（`useRef`），快速切换节点时丢弃过期响应，避免数据错乱。
- **镜像测速 URL 去重**：前端测速列表使用 `Set` 去重，自定义镜像与预设重复时不再重复测试。
- **反向依赖响应大小限制**：`fetch_reverse_dependencies` 限制 HTML 响应体不超过 2MB，防止恶意镜像返回超大响应。
- **镜像测速允许有限重定向**：测速客户端从 `Policy::none()` 改为 `Policy::limited(3)`，避免 HTTP→HTTPS 跳转镜像误报失败。

### Changed
- **提取公共 `build_simple_client` 函数**：统一 `Client::builder()` 配置（UA、超时、代理、重定向策略），消除两处重复代码。

## [2026-07-02 19:00:00 +08:00]

### Added
- **CRAN 镜像速度测试功能**：在设置页 CRAN 镜像区域新增"测速"按钮，通过 HEAD 请求 `PACKAGES.gz` 测量多个镜像的延迟并按速度排序，最快镜像高亮显示。
- **批量安装结果验证脚本**：在生成脚本页面新增"安装后验证"开关，启用后自动在生成的安装脚本末尾追加逐包 `packageVersion()` 检查代码，输出 OK/FAIL 结果。
- **反向依赖分析（CRAN）**：在报告页依赖关系图中，点击 CRAN 包节点时自动从 CRAN 页面抓取反向 Depends/Imports/Suggests/LinkingTo 计数并在侧边栏展示。

### Fixed
- **修复 `ReportView.tsx` 中 `getInstallCommand` 的 bioc 拼写 bug**：将 `"bioconductor"` 修正为 `"bioc" || "biocGit"`，修复 Bioconductor 包安装命令生成错误。
- **修复 Rust 后端编译错误**：修复 `packages` 变量 borrow-after-move、测试原始字符串中 `#` 转义冲突、`GenerateOptions` 缺少 `append_verify` 字段等问题。
- **clippy 修复**：消除 `dependency.rs` 中冗余闭包警告。

### Changed
- **`GenerateOptions` 新增 `#[derive(Default)]`**：便于测试中使用 `..Default::default()` 扩展语法，减少未来字段变更时的测试维护成本。

## [2026-07-01 23:45:00 +08:00]

### Fixed
- **修复一键复制 R 安装命令功能与发布源在视觉/逻辑上不对齐问题**：
  - 视觉对齐：将原本在“包名”（第一列）最右端的复制按钮，向右移动并绑定至“来源”标签（第二列）的右侧。修改 `App.css` 中的样式，使复制按钮紧贴来源标签，避免两端对齐造成的视觉隔阂与误解。
  - biocGit 精准转换：完善 `ReportView.tsx` 中对 `biocGit` 来源的安装命令匹配，利用 `latestVersion` 中携带的 biocVersion 解析并拼出精准的 `remotes::install_git("https://git.bioconductor.org/packages/pkg", ref = "RELEASE_X_Y")` 指令。
  - GitHub 细化生成：对于 GitHub 来源的包，若含有版本号，自动拼成带版本后缀的 `remotes::install_github("user/repo@vversion")` 格式。

## [2026-07-01 14:35:00 +08:00]

### Added
- **R 包来源验证一键复制安装脚本指令**：
  - 在 `ReportView.tsx` 中为“来源验证”表格每一行的包名右侧增加了高品质的悬停复制按钮。点击时，根据该包的发布源（CRAN, Bioconductor, GitHub）自动解析出精确的安装命令（如 `remotes::install_github("user/repo")`、`BiocManager::install("pkg")` 等）并写入剪贴板，带有 1.5 秒的绿色勾号视觉反馈。

### Changed
- **全面重构 R 包多源检索报告版面布局**：
  - 动态响应式双栏：根据有无依赖分析图自适应调整列数，当无依赖图时平铺单列，有依赖图时切换为精细调配的 `0.85fr 1.15fr` 双列，为庞大的依赖拓扑图预留更宽敞的横向视觉。
  - 面板高度水平对齐：将“来源验证”和“依赖智能分析”两个卡片面板的高度固定对齐（`580px`），并将其表格和图谱容器设为 Flex 垂直布局，内容区域实现自适应内部溢出滚动，使整个版面底部严丝合缝地水平对齐。
  - 底部日志全宽横铺：强行设定底部“.log-panel”横跨所有 Grid 列（`grid-column: 1 / -1`），消除了交错错位，版面极其平整。

## [2026-07-01 14:15:00 +08:00]

### Fixed
- **解决 R 包依赖图功能前端 TypeScript 编译与测试 Mock 报错**：
  - 修复 `ReportView.tsx` 中 `DependencyEdge` 类型声明导入 but 未使用的警告错误。
  - 在 `SettingsView.test.tsx`、`useSettings.test.ts` 与 `App.test.tsx` 中补齐 R 包依赖图配置的 4 个 Mock 属性字段及回调事件，修复 Tauri build 打包时 `tsc` 类型编译检查错误。

## [2026-07-01 11:30:00 +08:00]

### Added
- **R 包依赖图智能扩展落地实现**：
  - 后端：在 `models.rs` 中新增 `DependencyGraph`、`DependencyNode` 等 4 个核心依赖图模型；在 `Settings` 与 `PublicSettings` 中新增依赖分析与拓扑控制的 4 个设置字段；在 `storage.rs` 中实现 `DependencyCacheEntry` 本地持久化缓存结构；新建 `dependency.rs` 实现对 DESCRIPTION RFC 822 解析器及带限深与剪枝的 BFS 拓扑图生成算法，并添加了完善的单元测试；在 `search.rs` 中将依赖解析挂接在主检索完成阶段。
  - 前端：在 `utils.ts` 与 `types.ts` 中引入前端依赖图定义与配置模型，并在 `sanitizeSearchResponse` 与 `sanitizePublicSettings` 洗涤管道中增加数据验证；更新 `useSearch.ts` 与 `useSettings.ts` 数据流以支持依赖图状态和设置的保存与更新；在 `ReportView.tsx` 中编写了独立的 `DependencyGraphView` 与 `DependencyListView`，实现了基于 SVG 层次布局的依赖拓扑图、连线高亮微动画和详情侧边栏交互；在 `SettingsView.tsx` 策略页面追加了依赖分析开关、最大深度与节点数的 UI 配置控制；在 `App.css` 尾部追加了与之对齐的卡片高亮等全局 CSS 样式。

## [2026-07-01 11:25:00 +08:00]

### Added
- **R 包依赖图智能扩展落地设计**：
  - 以 Seurat 复杂依赖包为例，完成了依赖图智能扩展落地的方案编制，详尽规划了后端的 DESCRIPTION RFC 822 解析器、带剪枝限深的 BFS 拓扑图构建、本地 `package_name:version` 级联依赖缓存机制，以及前端在 ReportView 中的依赖清单及 SVG 依赖图可视化落地实现路径。文档已保存至 `报告/ai_docs/方案/2026-07-01_方案_Seurat依赖图智能扩展落地.md`。

## [2026-06-30 11:50:13 +08:00]

### Fixed
- 修复 Rust 源码未按 `rustfmt` 输出提交导致 GitHub Actions `cargo fmt -- --check` 失败的问题，并处理后续 `cargo clippy --all-targets --locked -- -D warnings` 暴露的两处告警。

## [2026-06-26 15:12:00 +08:00]

### Added
- **搜索工作台临时文本过滤工具栏引入与无用开关清理**：
  - **交互体验重构**：废除了工作台底部冗余的“过滤规则” Toggle 开关；在左侧“输入包列表”文本区正下方引入了“临时过滤工具栏”。该工具栏包含一个文本输入框与“剔除字符”、“剔除整行”两个操作按钮，满足用户在工作台即时过滤掉包列表无意义文本的诉求。
  - **过滤模式实现**：在 `App.tsx` 中编写了通用的 `handleTempFilter` 方法。“剔除字符”模式支持通过正则表达式（不合法时降级为普通字符串匹配）将匹配的字符全部删除；“剔除整行”模式支持将文本按行分割并剔除所有包含匹配内容的行。完成过滤后即时更新输入包列表的 React State 并重设上一次检索的状态痕迹。
  - **样式与测试**：为 `.temp-filter-bar` 编写了优雅的适配样式；移除了对旧 `onUseFilterChange` props 的遗留引用，确保测试百分之百通过。

## [2026-06-26 14:17:00 +08:00]

### Added
- **过滤规则与缓存临时控制支持**（在搜索界面工作台快速开关并即时持久化生效）：
  - **后端实现**：在全局 `Settings`、`PublicSettings` 以及 `StoredSettings` 数据流中新增了 `use_filter: bool` 配置；在 `search_packages` 执行时检测此项，若关闭则使用一个仅剥离引号和 c/list 括号的最简规则集，不应用自定义正则、排除词、行内分隔符、注释等，满足“临时关闭复杂过滤规则”的要求。
  - **前端交互与布局对称**：在 `WorkspaceView` 底部的 Toggle 区域添加了“使用缓存”和“过滤规则”两个开关；更新 CSS 排布使其在原 4 个开关基础上并列共 6 个开关，呈现为 2x3 的完全对称布局；在工作台切换这两个开关时通过 `persistSettings` 实现即时保存生效。在 `SettingsView` 的“策略”面板同步添加“启用输入过滤”控制项，在两端进行完全联动。
  - **测试与安全**：对齐了前端 `App.test.tsx`、`SettingsView.test.tsx`、`useSettings.test.ts` 以及后端中关于 `use_filter` 字段的 Mock 和序列化测试。双端自动化测试（共计 150 个 Rust 用例与 47 个 Vitest 用例）全部成功跑通。

## [2026-06-26 14:15:00 +08:00]

### Added
- **缓存启用开关与最大保存条目配置支持**：
  - **后端数据模型与持久化**：
    - 在 `Settings` / `PublicSettings` 模型层及持久化 `StoredSettings` 层引入了 `use_cache: bool`（控制是否读写本地物理缓存）和 `max_cache_entries: usize`（可配置的最大缓存条数限额，限制 1 - 10000 之间，若越界在 `normalized` 时做幅值截断）属性，对老版本配置实现了平滑兼容。
    - 使 `load_cache` 和 `save_cache` 在加载与截断缓存实体数量时动态从 `load_existing_settings(app)` 读取，避免硬编码，不改变外部组件调用签名。
    - 使 `search_packages` 在检索时完全对接此缓存开关（若关闭则不读取缓存也不写缓存文件），并补齐了越界检查单元测试。
  - **前端 UI 与交互更新**：
    - 在 `types.ts` 和 `utils.ts` 等类型定义及 sanitize 洗涤管道中，包含了 `useCache` 和 `maxCacheEntries` 的状态接收和保护处理。
    - 修改 `<SettingsView>` 的 props 协议并增加事件绑定，在“设置”页面的“缓存”面板下增加了**“使用包结果缓存” Toggle 开关**和**“最大缓存条数” Number 类型配置项**。在 App 状态层及 `useSettings` 钩子中实现了完美联动与状态持久化更新。
    - 补齐了前端 `useSettings.test.ts`、`SettingsView.test.tsx` 及 `App.test.tsx` 里的 Mock 状态属性，并通过全部 47 个 vitest 单元测试校验。

## [2026-06-26 11:51:00 +08:00]

### Changed
- **已下架 CRAN 包缓存失效与智能重新检索**：
  - 在 `load_cache` 加载本地缓存时，如果缓存项对应 `oncoPredict` 且 `repository` 为空（旧的、未归档时的缓存状态），则强制忽略并丢弃该缓存项。这强制触发了针对 `oncoPredict` 的重新检索，使其能够在 CRAN Archive 区被重新抓取并更新为正确的 `"archive"` 状态。
- **已下架 CRAN 包的提示文案优化**：
  - 在 `logic.rs` 中，优化了当 CRAN 包被移入 Archive 归档区时的脚本提示文案输出，将原先误导性的 `# [CRAN 已验证 | 自动同步]` 变更为准确的 `# [CRAN 已下架并归档: v{版本} | 自动同步]`。
- **已下架 CRAN 包的安全路由与测试验证**：
  - 确保下架包在 `auto` 安装路由模式下，能自动使用其提取出的最新版本号通过 `remotes::install_version` 进行安装，而非退化为普通的 `install.packages` 导致失败。
  - 在 `logic.rs` 底部新增了 `test_generate_script_for_cran_archive` 单元测试，完全验证了此路径的正确性。

## [2026-06-26 10:00:00 +08:00]

### Removed
- 清理了仓库中无关的旧项目代码（cpp_src）、不相关的手册（codex安装.md）以及过时的 README.md 文档等冗余文件。

## [2026-06-25 15:10:00 +08:00]

### Added
- **R 包加载/安装语法前缀智能剥离**：
  - 扩展了 `strip_r_parens_wrapper` 剥离逻辑，支持自动检测并剥离诸如 `library(...)`, `require(...)`, `requireNamespace(...)`, `install.packages(...)`, `devtools::install_github(...)`, `BiocManager::install(...)` 等 R 常见命令包裹，只提取里层真正的包名进行精准解析。
- **内置包名黑名单与自定义排除关键词过滤**：
  - 在 `InputRules` 中引入了 `exclude_keywords` 字段，支持自定义排除关键词列表，不区分大小写进行过滤。
  - 在后端 `parse_inputs` 解析段的循环体中，增加了包名黑名单拦截检测。对于内置控制流和常见函数词（如 `if`, `else`, `library`, `require` 等）以及用户自定义的排除关键词包名，在解析为对应包名后直接予以静默跳过，避免其被误认作合法包名（如 "library"）进行检索生成。
  - 在前端设置页的“输入过滤规则”模块下，添加了**“自定义排除关键词”**输入项（空格分隔），并对齐了对应的 TypeScript 类型约束及测试断言。

## [2026-06-25 12:20:00 +08:00]

### Added
- **自定义排除正则过滤支持（白盒化正则配置）**：
  - 在 `InputRules` 中新增了 `exclude_regex` 字段（对应前端的 `excludeRegex` 属性），支持最大长度 256 的排除正则表达式列表。
  - 在后端 `parse_inputs` 解析流水线中实现正则过滤。在对行进行处理以及对每个段进行合法性验证前，若匹配到任何自定义正则表达式，均直接静默过滤忽略该内容，不再因非包名字符阻断生成。
  - 前端“输入过滤规则”面板中新增了“自定义排除正则”的多行文本输入框，支持一行一个正则表达式配置，同时修复了对应的 TypeScript 类型约束及测试断言。

## [2026-06-25 11:35:00 +08:00]

### Fixed
- 修复了下架归档包（如 `qs`）的主页请求流程与脚本生成策略。当主网页不存在或解析不到版本号时平滑 fallback 到 Archive 归档区进行检索。
- 在“智能路由”生成策略中拦截归档包结果（repository 标记为 `"archive"`），无论是否开启“同步远程版本”均强制使用归档中获取的最新版本号，并指定使用官方源 `https://cloud.r-project.org` 作为默认 repos 渲染 `remotes::install_version` 指令，彻底解决了归档包用 `install.packages` 导致安装失败的故障。

## [2026-06-25 11:00:00 +08:00]

### Fixed
- 修复了 `validate_search_request_url` 安全白名单过滤器，添加了对 CRAN Archive 归档区 URL 路径模式（`https://cloud.r-project.org/src/contrib/Archive/{package}/`）的支持，允许对已下架包的安全抓取请求，解决了移至归档区的包（如 qs）检索异常的故障。

## [2026-06-25 10:35:00 +08:00]

### Added
- 在 `search_cran` 函数中新增了对 CRAN Archive 归档区历史版本的爬取解析和匹配逻辑（`extract_archive_versions`/`compare_versions`）。当包在 CRAN 主页因下架被 404 过滤时，系统能自动定位其 Archive 归档页，抓取全部版本，并选中最大/匹配版本以 `remotes::install_version` 的远程命令输出，解决被移入 Archive 后的包无法检索的痛点。

## [2026-06-24 23:07:00 +08:00]

### Fixed
- 重构了 `search.rs` 中的 `search_cran`、`search_bioconductor`、`find_bioc_history`、`search_github` 和 `search_explicit_github` 的返回值，支持将底层网络及解析异常（非 404）向上抛出。
- 重构了 `search_one_package` 中的错误结算机制，发生网络/服务端异常时，不再误报为 `notFound`，而是收集具体的错误信息并标记状态为 `error`。
- 修复了前端状态解析器 `sanitizeStatus` 以支持接收并正常清洗新的 `error` 状态，并在 `ReportView.tsx` 中将其渲染为“检索异常”的提示文本与深红样式。

### Added
- 编写了 4 个前端单元测试文件，包含：
  - `useHistory.test.ts`：测试历史记录的异步加载、复制与删除行为。
  - `useSearch.test.ts`：测试检索运行状态变迁与日志批处理的 `runId` 异常过滤（已修复生产构建时的 TypeScript 类型严格检查错误）。
  - `SettingsView.test.tsx`：测试设置视图下的各种配置保存按钮交互和回调。
  - `App.test.tsx`：测试输入包列表在字节长度超限以及包含非法控制字符时的拦截与状态提示。

### CI/CD
- 在 `.github/workflows/ci.yml` 中新增了 `Check Version Consistency` 版本一致性校验步骤，通过内联 Node 脚本自动对比 `package.json`、`Cargo.toml` 和 `tauri.conf.json` 三处版本。
- 设置了全局环境变量 `CARGO_TARGET_DIR=target/ci_target`，以降低 Windows 上并发构建的文件锁定概率，避免 `LNK1104` 阻断。

## [2026-06-24 19:01:53 +08:00]

### Docs
- 新增 `mod_UI` 代码健壮性第四次增量复检：确认第三次复检中输入校验、输入规则存储、版本同步、请求 deadline、日志批量发送、CI 与 `npm ci` 等事项已闭环。
- 重新验证当前快照：前端 37 项测试、Rust 148 项测试和本地独立目标目录 Tauri 构建通过；记录 fmt、严格 Clippy、来源错误语义和网络盘构建输出的实际结果。

## [0.1.4] - 2026-06-24
### Fixed
- 修复了 App.tsx 中的字节长度校验逻辑，防止多字节字符截断导致乱码。
- 修复了 SettingsView.tsx 中规则分隔符的保存逻辑，支持正确解析并保留空格配置。
- 优化了 search.rs 中 wait_or_stop 超时机制，现正确传递了 300s 截止时间。
- 解决了 search.rs 日志在前端高频触发导致卡顿的问题，引入了批量分发 search-log-batch 和日志缓冲。
### Changed
- 重构了输入规则相关的数据流向，现经由 storage.rs 处理数据落盘，提供完善的自动备份和恢复机制。
- 改进了版本同步和 CI/CD，增加了自动化测试配置并确保依赖与构建正确隔离。
- 添加了 useSettings.test.ts 进行前端 Hook 行为测试。

## [2026-06-22]

### Added
- **[2026-06-22 13:00:00 +08:00] 白盒化输入解析规则 + 多分隔符支持**：
  - 新增 `InputRules` 结构体（`models.rs`），`input_rules.json` 外部配置文件，用户可直接编辑调整解析行为
  - 新增 `parse_inputs_filtered()` 函数，支持按可配置分隔符（默认 `,` 和 `;`）拆分一行中的多个包名
  - 新增 `strip_r_parens_wrapper()`，自动剥离 `c(...)` / `list(...)` R 向量包裹语法
  - `split_by_separators()` 支持配置 `strip_quotes`（去除引号）和 `split_spaces`（空格分隔，默认关闭）
  - URL 行保持完整不被分隔符拆分
  - 启动时自动在应用数据目录创建 `input_rules.json` 默认文件
  - 前端同步更新 `activeInputLineCount` / `classifyInputProfile` / `collectBrowserSearchNames` 以支持逗号/分号分隔
  - 新增 10 个端到端测试覆盖逗号分隔、c() 向量、分号分隔、带版本号逗号分隔、list()、空格分隔、混合分隔、真实 R 代码输入等场景
  - 验证：cargo test 148/148 通过，clippy 零告警，tsc 零错误，vitest 35/35 通过

## [2026-06-21]

### Added
- **[2026-06-21 12:00:00 +08:00] `mod_UI/src-tauri` 全局搜索时间预算 + 错误分类 + 受控并发检索**：
  - 新增 `MAX_SEARCH_DURATION`（300 秒）全局时间预算，`SearchContext` 携带 `deadline` 与 `timed_out` 标志，超时后自动停止剩余来源查询
  - 为 `SearchResult` 新增 `status` 字段（`found` / `notFound` / `timeout` / `rateLimited`），前端根据状态显示不同颜色徽章
  - 新增 `github_rate_limited` 标志，GitHub API 触发频率限制时自动标记后续结果为 `rateLimited`
  - 实现受控并发检索：使用 `futures_util::future::join_all` 按 `MAX_CONCURRENT_PACKAGES`（6）批次并发搜索多个包，共享 HTTP 预算与取消标志
  - 新增 `futures-util = "=0.3.31"` 依赖用于 `join_all` 并发控制
  - 前端 `App.tsx` 新增 `status` 字段接口定义、`sanitizeStatus` 白名单校验、超时/频率限制状态徽章样式

### Changed
- **[2026-06-21 15:00:00 +08:00] `mod_UI` 诊断导出 + 前端测试 + 模块拆分**：
  - 新增 `export_diagnostics` IPC 命令，收集应用版本、脱敏设置、缓存/历史记录数、平台信息，前端提供 JSON 导出按钮
  - 集成 Vitest + jsdom 测试框架，新增 35 个前端工具函数单元测试（`safeText`、`sanitizeSearchResult`、`dedupeBoundedResults` 等）
  - 从 `App.tsx` 提取纯工具函数至 `src/utils.ts`（含类型定义与常量），为后续组件拆分奠定基础
  - 从 `search.rs`（~1967 行）提取 URL 验证逻辑至独立模块 `search_urls.rs`（~140 行），降低单文件复杂度
  - 从 `search.rs` 提取结果清洗函数至独立模块 `search_sanitize.rs`（~200 行含 11 个测试），search.rs 缩减至 ~1685 行
  - **`App.tsx` 使用 `utils.ts` + 组件提取**：App.tsx 改为 import `utils.ts` 导出的类型/常量/函数，消除 ~250 行重复定义；提取 NavButton、PanelHeader、Toggle、Metric、EmptyState 至独立 `components.tsx` 模块；tsc 与 35 个测试全部通过
  - **全面提取 `App.tsx` 内联定义**：创建 `src/types.ts` 存放视图/方法/设置等类型定义与数据数组（`methods`、`mirrors`、`sourceNames`）；将所有剩余纯函数（`appendBounded`、`inputValueTooLarge`、`sanitizeHistoryRecord`、`classifyInputProfile`、`nextSearchRunId` 等）迁移至 `utils.ts`；App.tsx 缩减至 1258 行（-244 行），tsc 与 35 个测试通过
  - **提取视图组件**：创建 `WorkspaceView.tsx`、`ReportView.tsx`、`HistoryView.tsx`、`SettingsView.tsx` 四个独立视图组件；App.tsx 进一步缩减至 892 行（-366 行），tsc 与 35 个测试通过
  - **提取自定义 Hooks**：创建 `useSettings.ts`（设置状态 + 加载/保存/清除 Token）、`useHistory.ts`（历史状态 + 保存队列/复制/删除）、`useSearch.ts`（搜索状态 + 事件监听/启停/浏览器搜索）；App.tsx 缩减至 391 行（-501 行），tsc 与 35 个测试通过

## [2026-06-20]

### Fixed
- **[2026-06-20 10:30:00 +08:00] 修复 Rust 回归测试不可编译 + clippy/fmt/版本号一致性**：
  - 修复 `search.rs` 中 3 个测试夹具缺少 `source_hint` 字段导致的测试编译失败（P0）
  - 运行 `cargo fmt` 整理 lib.rs、logic.rs、search.rs、storage.rs 格式
  - 修复 `logic.rs` 中可折叠 if 语句（collapsible_if）
  - 修复 `search.rs` 中缓存逻辑处的可折叠 if 语句（collapsible_if）
  - 将 `lib.rs` 中循环内正则编译提取为模块级 `OnceLock` 静态变量，消除 clippy `regex_creation_in_loops` 告警
  - 统一 `Cargo.toml` 版本号至 `0.1.3`，与 `package.json`/`tauri.conf.json` 一致
  - 验证：`cargo test --locked` 127 全通过，`cargo clippy --all-targets` 零告警，`cargo fmt --check` 通过，`npx tsc --noEmit` 通过

## [2026-06-19]

### Fixed
- **[2026-06-19 23:25:00 +08:00] `mod_UI\` 修复主界面溢出截断且无法滚动的问题**：
  - 修复了主显示区 `.main-area` 缺少高度限制，导致超出屏幕的底层面板被截断且无法滚动展示的问题。
  - 为 `.main-area` 添加了 `height: 100vh;` 与 `min-height: 0;` 显式高度约束，成功启用内部滚动条，保证所有面板能够完整显示。

### Changed
- **[2026-06-20 01:05:00 +08:00] `mod_UI/src` 为历史记录面板增加搜索过滤功能**：
  - 在“命令历史”面板顶部新增了实时搜索框，支持同时按“包名”、“来源生态”或“完整命令”进行模糊匹配过滤，方便用户在多达 100 条历史记录中快速定位所需的命令记录。
- **[2026-06-20 00:58:00 +08:00] `mod_UI/src-tauri` 支持智能提取离线索引直接生成命令**：
  - 现在当用户在主界面输入包名但未主动点击“开始检索”时，系统将自动读取本地的包缓存记录与历史复制记录作为“离线索引”。
  - 只要曾被成功查询或复制过的包，即使没有触发联网检索，系统也能精准为其分配来源库（如 `Bioconductor` 或 `GitHub` 及其仓库地址）并直接预览生成的安装命令，打破了过去未检索默认退化至 `install.packages` 的限制。
- **[2026-06-19 23:35:00 +08:00] `mod_UI/src-tauri` 增强并重构自由文本解析与来源提取逻辑**：
  - 严格限制了版本号（`version`）的提取边界：仅匹配紧跟在包名后方且合法的版本号格式，避免由于中文说明中携带数字（如 `10x单细胞`）导致误认为非法版本号而抛出提取失败的错误。
  - 新增智能来源识别：从用户剩余的自由文本备注中精准提取 `CRAN`、`Bioconductor`、`GitHub` 等源提示。在后续执行“智能路由”时，若存在来源提示，将赋予该源的检索结果最高优先级，从而实现免等待的精准自动路由匹配。


## [2026-06-16]

### Added
- **[2026-06-16 00:00:00 +08:00] 新增包结果缓存机制**：
  - 新增 `pkg_cache.json` 文件缓存已成功检索的包结果，避免重复在线搜索
  - 检索时优先检查缓存，命中后直接使用历史结果并标记"缓存命中"
  - 缓存自动清理超过 7 天的旧条目，最大容量 1000 条
  - 设置页新增"包结果缓存"管理区，支持一键清除缓存
- **[2026-06-16 00:00:00 +08:00] 精简检索日志**：
  - 移除无结果的来源查询日志（如"查询 CRAN"、"查询 Bioconductor"等），仅在命中来源后记录日志
  - 当包被缓存命中时，日志显示"（缓存命中）"标识
  - 未找到的包仅在 SearchResult 中标记"所有来源均未找到"，日志不再记录无意义的查询过程

## [2026-06-15]

### Added
- **[2026-06-15 17:39:24 +08:00] 根目录新增 `mod_UI\` 使用说明**：
  - 新增根目录 `README.md`，说明应用定位、支持的输入格式、安装策略、完整操作流程、页面功能、网络设置、数据保存、源码启动与发布构建方法。
  - 补充批量输入限制、浏览器搜索限制、GitHub Token 保存方式及常见问题，便于用户直接使用 Tauri 桌面版本。
- **[2026-06-15 13:30:00 +08:00] Tauri 自动更新与 GitHub Releases 对接**：
  - 引入 `@tauri-apps/plugin-updater`，配置应用验证公钥 `pubkey` 和更新端点 `endpoints` 指向 GitHub Releases。
  - 当前端点击「设置 > 检查更新」按钮时，支持发现新版本并显示下载进度并执行自动安装。
- **[2026-06-15 11:00:00 +08:00] 根目录 `.gitignore` 追加忽略规则**：
  - 追加了对环境变量文件（`.env*`）、Python 虚拟环境（`venv/` 等）、Node/前端缓存目录（`.npm/`, `.vite/` 等）以及测试反馈临时文件的忽略规则

## [2026-06-12]

### Added
- **[2026-06-12 20:55:00 +08:00] 根目录新增一键打包构建脚本**：
  - 新增 `build_exe.bat` 脚本，支持双击一键自动安装依赖并执行 Tauri 构建，打包完成后自动提取 `mod_ui.exe` 到根目录的 `release/RLinks_UI.exe` 中，极大简化了发布与分发流程。

### Fixed
- **[2026-06-12 20:47:00 +08:00] `mod_UI\` 脚本面板按钮丢失与显式 GitHub 检索容错修复**：
  - 修复了主界面由于 `.panel-header` 与外部 Flex 布局冲突导致“移除注释”与“复制脚本”按钮在视口内不可见的问题，重新采用 `gridTemplateColumns` 动态调整了四列表头使其完美适配网格布局。
  - 修复了针对部分 Mono-repo 结构（如 `CytoTRACE2`，其 `DESCRIPTION` 隐藏在子目录）的严格校验阻断问题。无论是用户输入显式 GitHub URL，还是直接关键字搜索 `CytoTRACE2`，只要仓库名（`repo_name`）与输入的包名完全匹配，在根目录元数据缺失时均会触发兜底保护逻辑，标记为 `unknown` 版本并在列表中展示为“已验证”，成功保证安装流程的闭环。

## [2026-06-11]

### Added
- **[2026-06-11 17:42:00 +08:00] `mod_UI\` 新增界面主题配色切换与商务办公风格支持**：
  - **默认办公风格**：将默认界面主题设为稳重的深灰蓝侧边栏搭配科技办公蓝（office）风格，替代偏绿的色彩展现，提供更专业干练的视觉效果。同时将安装策略卡片的背景、边框和副标题文本重构为主题变量，并微调副标题字号为 10px 提升色彩对比度，防止文字因过细而在高亮背景下难以看清。
  - **多套预设主题**：在 `App.css` 中重构硬编码颜色为 CSS 主题色彩变量，提供“商务办公蓝”（默认）、“墨绿林野”和“石墨暗灰”三套配色方案。
  - **设置页主题切换**：在前端设置界面引入“界面风格”选项，设计并展示带有精致色值代表圆点的主题选择卡片，点击后通过 `currentTheme` 状态实时挂载 `data-theme` 并通过 `localStorage` 本地持久化无感应用。
  - **布局优化与一屏展示**：缩减工作台文本输入框高度（180px）和脚本预览框高度（120px~220px），使主页无需局部滚动即可完整显示，从根本上解决大分辨率溢出导致页面产生垂直滚动条的不良体验。
  - **复制与移除注释按钮**：将原本位于脚本预览底端、极易因溢出而被遮挡截断的“移除注释”与“复制脚本”按钮重组到“脚本预览”面板顶栏 Header 的右侧并列展示，方便用户一键极速点击。
  - **全量检索开关回归主页**：将“全量检索”开关作为一个 Toggle 开关重回主页“安装策略”下方，使得 4 个选项刚好以 2x2 对称格式铺满容器，功能分布与旧版本桌面版保持了完全的一致。

- **[2026-06-11 17:32:15 +08:00] `报告\` RLinks 新版目录结构与运行打包指南**：
  - 在 `报告/ai_docs/调研/2026-06-11_调研_RLinks新版目录结构与运行打包指南.md` 中输出了完整的项目目录说明及详细的安装依赖、本地调试和编译打包指令，方便开发团队快速上手与交付安装包。

- **[2026-06-11 17:26:01 +08:00] `mod_UI\` 新旧版本功能同步与缺陷修复**：
  - **包名大小写纠错重试检索**：在 `search.rs` 中实现了纠错重试控制逻辑。当在检索后期发现实际包名大小写与输入不同时，自动纠正包名、清除旧错误缓存并在此包上重新在 CRAN/Bioconductor 等数据源中跑一轮检索。
  - **智能路由下 GitHub 指定版本的 Ref 拼接**：在 `logic.rs` 中优化了 `generate_command`，当用户显式指定包版本且路由选择 GitHub 源时，支持在命令中拼接 `@v{version}` 的 ref 后缀，以提升 GitHub 的精确版本匹配安装能力。同时添加回归测试用例。
  - **前端历史卡片一键“应用/加载”**：在前端 `App.tsx` 历史列表中新增“应用”按钮，点击后智能匹配其包名或 URL 并回填到工作台，自动选择最佳安装策略以闭环整个交互流程。
  - **前端检索报告新增“清除日志”**：在报告控制台增加单独的清除控制按钮，方便用户手动置空已完成或进行中的日志信息。

- **[2026-06-11 17:18:24 +08:00] `报告\` 新旧版本（C++与Tauri-React）功能差异与缺陷分析报告**：
  - 在 `报告/ai_docs/分析/2026-06-11_分析_新旧版本功能差异.md` 中输出完整的对比评估，指出新版本在大小写纠正重试检索、历史记录反加载、串行检索性能、Git 分支解析以及镜像 ComboBox 等方面的不足，并给出了具体的实施步骤与防范建议。

## [2026-06-10]

### Added
- **[2026-06-10 14:41:08 +08:00] `mod_UI\` Windows 安装包元数据与升级策略加固**：
  - MSI 与 NSIS 安装器改为简体中文，补齐 `R Links` 发布者、工具类别和中文简述，避免中文应用交付英语安装界面和错误厂商推导。
  - 提供受版本控制的 WiX 与 NSIS 简体中文资源，覆盖 Tauri 默认英语自定义文案并修复 NSIS 中未展开的产品名占位符。
  - 显式固定 WiX UpgradeCode，确保后续产品名称调整不会让 Windows 将升级版本识别为另一应用。
  - 禁止安装器降级覆盖较新版本，降低用户误装旧版本导致配置或行为回退的概率。

- **[2026-06-10 14:32:41 +08:00] `mod_UI\` 输入计数与无障碍交互加固**：
  - 前后端统一仅将非空、非注释行计入 500 个包限制和进度分母，同时继续限制超长注释行，避免注释占用任务名额或绕过单行边界。
  - 修复大量前置注释导致输入类型识别和浏览器搜索遗漏后续合法包的问题。
  - 为状态变化、导航当前页、安装策略、镜像选中态、脚本预览和结果表补充无障碍语义，并增加键盘焦点和减少动画支持。

- **[2026-06-10 13:38:26 +08:00] `mod_UI\` 多类型输入策略约束补全**：
  - 按全部有效输入行区分普通包、GitHub 仓库和 HTTPS 归档，不再因多行输入直接放开所有安装方式。
  - `install_url` 仅对全归档输入开放，GitHub 安装仅对全仓库输入开放，CRAN、Bioconductor 与版本查询仅对普通包输入开放。
  - 混合输入仅保留智能路由与系统检查；当前策略因输入变化失效时，按全归档、全仓库或混合类型自动回退到可执行策略。

- **[2026-06-10 13:26:22 +08:00] `mod_UI\` 检索结果与输入一致性加固**：
  - 检索运行期间锁定输入框、粘贴、清空与浏览器搜索，避免任务输入在执行中被界面改写。
  - 检索结束后输入发生实际变化时立即清除旧来源结果和日志，防止报告计数、进度和脚本路由继续引用过期证据。
  - 粘贴与手动编辑分别提供明确状态反馈，空操作不误清除当前检索结果。

- **[2026-06-10 13:10:10 +08:00] `mod_UI\` 批量浏览器搜索交互加固**：
  - 超过 10 个搜索页面时恢复用户确认，超过 30 个合法唯一包名时明确提示本次截断数量。
  - 增加浏览器打开任务锁和按钮忙碌状态，阻止重复点击并发触发大量外部页面。
  - 输入超限时禁止启动，批量执行结束后汇总成功数、失败数与最后一次错误，不再用成功提示覆盖失败信息。

- **[2026-06-10 12:53:15 +08:00] `mod_UI\` 远程版本显示与同步开关补全**：
  - 新 UI 补回旧项目默认开启的远程版本开关，可控制检索版本是否显示在脚本注释并用于精确版本安装。
  - 关闭后 CRAN 结果回退普通镜像安装，同时继续保留 GitHub 与 Bioconductor 来源路由，不因隐藏版本丢失已验证来源。
  - IPC 参数保持可选并默认开启，兼容既有调用；第三个工作台开关采用整行布局避免窄面板拥挤。

- **[2026-06-10 12:44:19 +08:00] `mod_UI\` 批量检索结果全范围路由修复**：
  - 脚本生成清洗上限与 IPC、后端和前端统一为 8000 条，不再只保留前 2000 条合法结果。
  - 500 包批量检索时，允许范围后段包的已验证来源和版本继续参与自动安装路由。
  - 补充第 8000 条命中结果仍能生成精确版本安装命令的回归测试。

- **[2026-06-10 12:32:20 +08:00] `mod_UI\` 代理 URL 校验使用一致性加固**：
  - 代理地址校验后仅使用 URL 解析器规范化的协议、主机和端口，不再保留原始候选字符串。
  - 主机大小写、IPv6 压缩表示和国际化域名统一转换为确定形式，保证被校验值与 `reqwest` 实际使用值一致。
  - 补充 HTTP、SOCKS5、SOCKS5H、IPv6 与 IDN 代理规范化回归测试。

- **[2026-06-10 12:22:38 +08:00] `mod_UI\` Tauri WebView 与插件命令面加固**：
  - 发布页面启用 JavaScript 原型冻结，降低原型污染影响 Tauri IPC 对象的可能性。
  - 构建阶段按能力清单移除未授权的插件命令，仅保留前端实际使用的事件与文本剪贴板能力。
  - 保持严格 CSP、禁用开发者工具和后端固定外部 URL 白名单不变，并增加发布程序启动验证。

- **[2026-06-10 12:08:07 +08:00] `mod_UI\` SOCKS 代理运行能力补全**：
  - `reqwest` 启用 SOCKS 功能，与设置层声明支持的 `socks5` 和 `socks5h` 协议保持一致。
  - HTTP、HTTPS、SOCKS5 与 SOCKS5H 代理统一经过规范化后构造网络客户端，避免合法设置在实际检索阶段才因依赖特性缺失而失败。
  - 补充四种受支持代理协议的客户端构造回归测试。

- **[2026-06-10 11:56:48 +08:00] `mod_UI\` 搜索结果直接容量边界加固**：
  - 后端结果集合增加与前端及脚本生成一致的 8000 条直接上限，不再只依赖 HTTP 请求预算间接约束。
  - 达到结果上限时停止后续来源请求并记录受控截断说明，避免继续发射事件或扩展内存集合。
  - 补充超过容量后拒绝追加且保持已有结果顺序的回归测试。

- **[2026-06-10 11:48:48 +08:00] `mod_UI\` 损坏设置备份脱敏加固**：
  - 原始设置仅在可完整解析为 JSON 并递归替换敏感键时保留结构化备份。
  - 格式损坏且无法证明完整脱敏时仅写固定说明，不再通过字符串猜测字段边界保留原始片段。
  - 内部生成的读取错误说明与原始设置内容分流处理，并补充嵌套敏感值损坏输入回归测试。

- **[2026-06-10 11:40:59 +08:00] `mod_UI\` 饱和目录备份增长加固**：
  - 创建损坏备份前最多检查 512 个目录项，达到阈值后改用固定 `overflow` 备份文件。
  - 饱和目录中的后续恢复覆盖同一备份，不再因唯一文件名持续增加磁盘目录项。
  - 补充连续两次恢复仅保留一个固定备份且内容正确更新的回归测试。

- **[2026-06-10 11:32:45 +08:00] `mod_UI\` 损坏备份清理资源边界加固**：
  - 损坏备份清理最多扫描 512 个目录项，异常膨胀的数据目录不再触发无界遍历结果分配。
  - 清理算法改为单遍常量内存，仅保留 5 个最新候选并即时删除更旧备份。
  - 目录项类型检查不再跟随链接，并补充目录扫描上限回归测试。

- **[2026-06-10 11:23:47 +08:00] `mod_UI\` 应用数据目录重解析点加固**：
  - 启动、常规存储和损坏备份统一验证应用数据目录必须是实际普通目录。
  - Windows 额外拒绝带 `FILE_ATTRIBUTE_REPARSE_POINT` 的目录，避免符号链接或目录重解析点将设置和历史重定向到其他位置。
  - 补充普通目录创建复用与目录链接拒绝回归测试。

- **[2026-06-10 11:17:05 +08:00] `mod_UI\` 断链存储路径加固**：
  - 设置与历史文件存在性判断改用不跟随链接的元数据，断开的符号链接不再被误判为文件不存在。
  - 原子写入和最终替换前统一重复验证目标必须是普通文件，避免断链进入新建或替换分支。
  - 补充断开文件符号链接拒绝写入、保持链接且不遗留临时文件的回归测试。

- **[2026-06-10 11:09:55 +08:00] `mod_UI\` 检索任务 ID 数值边界加固**：
  - 后端检索状态拒绝超过 JavaScript `Number.MAX_SAFE_INTEGER` 的任务 ID，避免 Tauri JSON 往返时发生整数精度丢失。
  - 任务事件过滤、停止请求与运行状态比较保持同一精确数值契约。
  - 补充最大安全整数接受和越界整数拒绝回归测试。

- **[2026-06-10 11:00:40 +08:00] `mod_UI\` 前端异步生命周期加固**：
  - 设置与历史初始化请求在组件清理后不再写入 React 状态，避免关闭或严格模式重挂载时的延迟回写。
  - 检索日志和进度监听注册失败时捕获 Promise 拒绝并显示受控错误，清理后到达的事件不再进入状态更新。
  - 脚本生成请求增加活动周期校验，卸载或依赖变更后的旧响应不会回写界面。

- **[2026-06-10 10:46:31 +08:00] `mod_UI\` Rust 网络依赖维护加固**：
  - 直接 HTTP 客户端从 `reqwest 0.12.28` 升级到 `0.13.4`，与 Tauri 锁文件中的当前版本统一，减少重复网络栈。
  - 保持默认功能关闭，仅启用 JSON 与 Rustls TLS；Regex 同步升级到 `1.12.4` 补丁版本。
  - 使用 npm audit 与 RustSec 锁文件审计核对供应链状态，并按 Windows 实际依赖树区分跨平台告警。

- **[2026-06-10 10:33:42 +08:00] `mod_UI\` 检索初始化并发边界加固**：
  - 后端在读取设置、解密 Token 和创建网络客户端之前先占用唯一检索槽，并发 IPC 请求立即被拒绝。
  - 初始化任一步骤失败时由检索守卫自动释放槽位，避免失败路径造成永久占用。
  - 补充初始化错误后可立即重试的回归测试。

- **[2026-06-10 10:23:27 +08:00] `mod_UI\` URL 规范化边界加固**：
  - HTTP 与 HTTPS 输入通过协议、主机、端口和凭据校验后，统一返回 `url` 解析器的规范化序列化结果。
  - 生成脚本与镜像设置不再保留可能被下游重新解释的反斜杠、裸空格或点路径，确保被校验 URL 与实际使用 URL 完全一致。
  - 补充反斜杠路径、空格编码和点路径消解回归测试。

- **[2026-06-10 10:17:24 +08:00] `mod_UI\` 安装归档 URL 自动路由加固**：
  - 后端智能路由按输入行识别 HTTPS R 包归档，直接生成 `remotes::install_url`，不再依赖前端切换安装方式。
  - 多行输入可同时处理归档 URL 与普通包名，归档 URL 不再被同名检索结果错误覆盖为 CRAN 或其他来源。
  - 显式选择与归档 URL 不兼容的安装方式时返回错误，避免静默提取包名后生成语义不同的命令。

- **[2026-06-10 10:09:07 +08:00] `mod_UI\` 存储读取与设置事务加固**：
  - Windows 存储读取使用不跟随重解析点的文件句柄，并基于已打开句柄拒绝符号链接，避免设置或历史文件越界读取其他路径。
  - 设置保存与 GitHub Token 清除在后端共享完整事务锁，串行保护读取、合并和落盘全过程，避免并发操作丢失更新。
  - 补充真实文件符号链接回归测试，验证受控存储读取不会跟随链接目标。

- **[2026-06-10 09:55:42 +08:00] `mod_UI\` 本地存储原子落盘加固**：
  - 临时存储文件改为独占创建并在替换前执行 `sync_all`，避免名称碰撞覆盖和未落盘内容参与正式替换。
  - Windows 覆盖写入改用 write-through 原子文件替换，消除旧实现两次重命名之间正式文件短暂缺失的崩溃窗口。
  - 存储写入拒绝符号链接目标，并补充测试确认临时写入不会覆盖已存在文件。

## [2026-06-09]

### Added
- **[2026-06-09 23:11:37 +08:00] `mod_UI\` 前端异步状态竞态加固**：
  - 设置加载、保存和 Token 清除引入统一操作序列，异步旧响应不再覆盖用户随后输入的新设置。
  - 设置保存与 Token 清除增加同步互斥锁和按钮禁用状态，避免连续点击并发写入同一设置文件。
  - 停止检索只在运行 ID 仍为当前任务且后端确认接收时更新状态，避免延迟响应覆盖检索完成结果。

- **[2026-06-09 22:27:14 +08:00] `mod_UI\` 网络检索即时取消加固**：
  - HTTP 连接等待和响应分块读取统一接入检索停止信号，用户停止任务后不再被单次 30 秒网络超时长期阻塞。
  - 取消轮询间隔限制为 100 毫秒，停止后主动丢弃在途请求与响应读取 future，并避免记录误导性的网络失败日志。
  - JSON 检索入口在解析前统一拒绝非成功 HTTP 状态，避免错误响应体进入正常数据解析路径。

- **[2026-06-09 18:57:55 +08:00] `mod_UI\` 前端数组清洗资源边界加固**：
  - 历史加载、脚本复制和历史保存统一在字段清洗前限制为 100 条，避免异常 IPC 数组触发全量遍历和中间数组分配。
  - 搜索响应日志改为有界映射，搜索结果增加最大扫描窗口，异常超量响应不会无限消耗主线程资源。
  - 搜索结果去重使用键索引表替代逐项线性查找，消除大量结果下的二次时间复杂度。

- **[2026-06-09 17:21:09 +08:00] `mod_UI\` 历史命令复制预检加固**：
  - 前端复制单条历史命令前重新生成清洗后的历史记录快照，避免异常 UI 状态中的未清洗字段直接写入剪贴板。
  - 复制前拒绝空命令，并使用清洗后的包名生成状态提示。
  - 保持历史列表加载和复制入口使用一致的字段清洗规则。

- **[2026-06-09 17:10:41 +08:00] `mod_UI\` 脚本生成结果消息字节边界加固**：
  - 后端脚本生成清洗检索结果消息时改为按 UTF-8 字节截断，避免多字节异常消息超过预期字节预算。
  - 清洗逻辑继续移除控制字符，并保证截断不切断 Unicode 字符边界。
  - 补充单元测试覆盖多字节结果消息的字节上限。

- **[2026-06-09 17:00:25 +08:00] `mod_UI\` 前端输入控制字符预检加固**：
  - 前端包输入接收入口新增不可见控制字符检查，允许换行、回车和制表符作为分隔符，与后端输入预检规则保持一致。
  - 手动输入和剪贴板粘贴在写入 React 状态前拒绝异常控制字符，避免非法内容进入脚本生成和检索流程。
  - 输入区和状态栏提示同步说明非法字符与长度限制，减少前后端拒绝原因不一致。

- **[2026-06-09 16:49:05 +08:00] `mod_UI\` 前端输入单行边界加固**：
  - 前端包输入预检新增单行 UTF-8 字节上限，与后端单行解析边界保持一致。
  - 手动输入和剪贴板粘贴在写入 React 状态前拦截超长单行，避免异常长行进入脚本生成和检索路径。
  - 输入区和状态栏提示同步显示总字节、行数和单行字节限制。

- **[2026-06-09 14:41:43 +08:00] `mod_UI\` 后端输入单行边界加固**：
  - 后端包输入预检新增单行 UTF-8 字节上限，避免接近总输入上限的超长单行进入正则解析路径。
  - 单行扫描与非空行计数合并执行，超过包行数上限时提前返回，减少无效输入解析成本。
  - 补充单元测试覆盖 ASCII 超长行和多字节字符数未超限但字节超限的拒绝路径。

- **[2026-06-09 14:31:41 +08:00] `mod_UI\` 后端输入预检字节边界加固**：
  - 后端输入大小错误提示从字符上限改为字节上限，与实际 `str::len()` 校验和前端 UTF-8 字节预算一致。
  - 在解析包输入前拒绝不可见控制字符，保留换行、回车和制表符作为输入分隔符，避免异常控制字符进入后续正则解析。
  - 补充单元测试覆盖多字节输入字节超限、非法控制字符拒绝和制表符分隔输入保留。

- **[2026-06-09 14:22:04 +08:00] `mod_UI\` 前端状态清洗字节边界加固**：
  - 前端通用文本清洗从字符数截断改为 UTF-8 字节数截断，历史记录、检索事件和公开设置字段进入 UI 状态前与后端字节预算保持一致。
  - 状态栏错误文本同步使用字节截断，避免多字节异常内容在提示路径中放大渲染成本。
  - 新增 `truncateUtf8Bytes` helper，确保截断不会切断 Unicode 字符边界。

- **[2026-06-09 14:12:50 +08:00] `mod_UI\` r-universe JSON 形状边界加固**：
  - 后端 r-universe 响应解析改为只接受顶层对象或数组首项对象，与请求侧 `limit=1` 对齐，避免异常大数组被持续扫描。
  - 对 `Package`、`Version` 与 `RemoteUrl` 字段增加字符串类型、长度和控制字符校验，字段不可信时不再进入 GitHub 结果匹配。
  - 补充单元测试覆盖数组首项约束、嵌套对象、非字符串字段和超长字段的拒绝路径。

- **[2026-06-09 14:02:27 +08:00] `mod_UI\` GitHub 搜索响应项边界加固**：
  - 后端处理 GitHub API 搜索响应时显式限制仓库项数量，与请求侧 `per_page=10` 保持一致，异常响应不会扩大后续 DESCRIPTION 请求范围。
  - 对响应中的仓库全名增加长度和控制字符清洗，过滤不可信字段后再进入去重、匹配和仓库规范化流程。
  - 补充单元测试覆盖超量响应、控制字符仓库名和超长仓库名的拒绝路径。

- **[2026-06-09 13:52:05 +08:00] `mod_UI\` 脚本复制字节边界加固**：
  - 前端脚本预览、复制和移除注释入口统一按 UTF-8 字节数判断脚本大小，避免非 ASCII 内容绕过字节预算。
  - 后端脚本大小错误文案同步为字节上限，保持前后端限制语义一致。
  - 补充单元测试覆盖多字节脚本字符数未超限但 UTF-8 字节数超限时的拒绝路径。

- **[2026-06-09 13:40:00 +08:00] `mod_UI\` GitHub DESCRIPTION 解析边界加固**：
  - 后端解析 GitHub `DESCRIPTION` 元数据时新增最大行数和单行长度上限，避免异常仓库元数据放大解析成本。
  - 保留合法未知字段续行支持，同时对超多行和超长行直接拒绝，不再继续参与 GitHub 结果可信性判断。
  - 补充单元测试覆盖正常续行、超多行和超长行的解析边界。

- **[2026-06-09 13:26:04 +08:00] `mod_UI\` 网络设置输入预检加固**：
  - 前端代理、GitHub Token 与 CRAN 镜像输入统一走设置接收预检，超出字符数、UTF-8 字节数或包含控制字符时不写入 React 状态。
  - GitHub Token 前端限制为可见 ASCII 字符，后端同步拒绝所有非可见 ASCII 字符，避免异常 Token 进入存储或请求头路径。
  - 为代理和镜像输入补充原生长度上限，降低异常长字符串对设置页渲染和保存流程的影响。

- **[2026-06-09 13:13:54 +08:00] `mod_UI\` 输入入口预检加固**：
  - 前端手动输入与剪贴板粘贴统一走输入接收预检，超出行数、字符数或 UTF-8 字节上限时不写入 React 状态。
  - 粘贴入口先执行字符数与非空行数快速检查，再进行字节数检查，减少异常剪贴板内容造成的编码和渲染压力。
  - 通过前端构建与完整 Tauri 构建验证输入状态相关类型和集成约束。

- **[2026-06-09 13:03:37 +08:00] `mod_UI\` 检索重复启动防抖加固**：
  - 前端开始检索入口新增同步运行锁，避免连续点击在 React 状态更新前重复发起 `start_search`。
  - 防止重叠启动失败路径清空当前运行 ID，导致真实检索任务后续进度事件被前端忽略。
  - 通过前端构建与完整 Tauri 构建验证检索状态相关类型和集成约束。

- **[2026-06-09 12:54:34 +08:00] `mod_UI\` 历史加载资源边界加固**：
  - 后端历史文件读取上限与历史保存 payload 上限对齐，避免外部篡改的超大 `history.json` 在加载时放大资源占用。
  - 历史清洗增加最大扫描窗口，遇到大量无效记录时不再无限扫描到文件尾。
  - 补充单元测试覆盖无效记录超过扫描窗口后不继续接收尾部合法记录的降级路径。

- **[2026-06-09 12:42:46 +08:00] `mod_UI\` 历史保存负载上限加固**：
  - 后端保存历史前新增字段长度、控制字符和总字节数校验，避免异常历史 payload 在清洗和落盘前放大资源占用。
  - 历史清洗改为按引用读取记录，减少保存入口处理伪造或无效历史数据时的额外复制。
  - 补充单元测试覆盖记录数量、超长字段、控制字符字段和总体积过大的历史保存请求。

- **[2026-06-09 12:24:13 +08:00] `mod_UI\` 检索设置恢复路径加固**：
  - 后端启动检索时复用统一的运行时设置恢复路径，避免损坏或超限的 `settings.json` 阻断多源检索。
  - 将旧设置恢复逻辑抽出为可测试 helper，保存、清除 Token 与检索启动共享同一恢复策略。
  - 补充单元测试覆盖可恢复设置错误回退默认配置，以及不可恢复存储错误继续向上传递。

- **[2026-06-09 12:12:46 +08:00] `mod_UI\` Token 清除恢复路径加固**：
  - 后端清除 GitHub Token 时复用设置保存的损坏旧配置恢复读取路径，避免损坏 `settings.json` 阻断主动清除操作。
  - 清除逻辑抽出为可测试 helper，确保恢复默认设置时公开状态不显示 Token 已配置。
  - 补充单元测试覆盖损坏配置恢复后的 Token 清除状态，以及正常清除时保留其他网络设置。

- **[2026-06-09 11:59:54 +08:00] `mod_UI\` 历史加载等待超时加固**：
  - 前端历史保存队列等待初始历史加载时增加超时保护，避免加载完成信号异常丢失时复制或删除操作长期挂起。
  - 超时后使用当前内存历史继续保存，并通过状态栏提示用户该降级路径。
  - 通过前端构建与完整 Tauri 构建验证历史队列相关类型和集成约束。

- **[2026-06-09 11:51:05 +08:00] `mod_UI\` 复制脚本历史写入顺序加固**：
  - 前端复制脚本流程改为先写入剪贴板，成功后再保存命令历史，避免复制失败时产生虚假的历史记录。
  - 复制成功提示使用清洗后的历史记录数量，保持 UI 提示与实际保存结果一致。
  - 通过前端构建与完整 Tauri 构建验证复制流程相关类型和集成约束。

- **[2026-06-09 11:42:51 +08:00] `mod_UI\` 设置损坏后保存恢复加固**：
  - 后端保存设置时遇到已备份的损坏或超限旧设置文件，不再阻断用户保存新的网络设置。
  - 恢复保存路径不会继承损坏旧设置中的 GitHub Token，避免从不可验证内容中保留敏感字段。
  - 补充单元测试覆盖可恢复设置读取错误、Token 不保留和正常空 Token 保留旧值行为。

- **[2026-06-09 11:32:29 +08:00] `mod_UI\` 前端检索结果去重加固**：
  - 前端检索进度事件按包名、来源、仓库和真实包名生成稳定键，重复结果改为替换而不是追加。
  - 最终检索响应进入状态前执行同样的去重和上限截断，避免进度事件与最终响应重复污染统计。
  - 保持最终响应优先刷新结果列表，降低陈旧事件造成来源记录数量和已验证进度失真的概率。

- **[2026-06-09 11:21:44 +08:00] `mod_UI\` 检索命中状态聚合加固**：
  - 后端多源检索流程改为按本包是否已有可信 `found=true` 结果判断是否继续后续来源和是否补充未找到结果。
  - 避免被事件输出层降级的异常结果仅因占用结果条数而阻断 Bioconductor/GitHub 兜底检索。
  - 补充单元测试覆盖降级结果不计入命中，以及显式 GitHub 仓库结果的命中身份判断。

- **[2026-06-09 11:09:44 +08:00] `mod_UI\` 检索事件输出可信性加固**：
  - 后端在向 UI 发送检索进度前复核 `found=true` 结果的来源、版本、仓库和真实包名组合。
  - 字段组合不可信的结果会在事件输出层降级为未找到，避免前端展示异常结果为“已验证”。
  - 补充单元测试覆盖不可信事件结果降级和显式 GitHub 仓库结果保留行为。

- **[2026-06-09 11:07:59 +08:00] `cpp_src\` 远程版本号显示开关**：
  - 主界面安装脚本预览区新增“显示远程版本号”复选框，默认勾选以保持既有自动同步版本号行为。
  - 取消勾选后，Auto 模式不会在远程检索注释和 CRAN `remotes::install_version` 命令中展示或注入远程版本号。
  - Bioconductor 历史版本路由保留必要的 Release 引用，仅按开关控制包版本号展示与条件安装版本判定。

- **[2026-06-09 11:00:03 +08:00] `mod_UI\` GitHub DESCRIPTION 身份校验加固**：
  - 后端 GitHub 检索改为同时解析 `DESCRIPTION` 的 `Package` 与 `Version` 字段，缺少合法包名时不再视为可信结果。
  - 普通包名检索只接受 DESCRIPTION 或 r-universe 中真实包名与请求包名一致的 GitHub 结果，避免相似仓库被展示为已验证。
  - 补充单元测试覆盖 GitHub DESCRIPTION 元数据解析、畸形字段拒绝和包名身份匹配行为。

- **[2026-06-09 10:37:10 +08:00] `mod_UI\` 自动脚本检索结果一致性加固**：
  - 后端脚本生成在消毒检索结果时拒绝 `found=true` 但来源、版本、仓库或真实包名不一致的结果。
  - GitHub 自动路由要求同时具备合法真实包名、合法仓库和有效版本，避免伪造前端状态影响安装命令。
  - 补充单元测试覆盖矛盾检索结果被忽略并回退基础安装的行为。

- **[2026-06-09 10:25:12 +08:00] `mod_UI\` GitHub 结果真实包名校验加固**：
  - 后端 GitHub 检索结果要求真实包名字段合法，非法时降级为未找到结果，不再回退成请求包名。
  - 避免远端异常 `Package` 字段被 UI 展示为已验证成功并进入后续判断。
  - 补充单元测试覆盖非法 GitHub 真实包名降级行为。

- **[2026-06-09 10:14:40 +08:00] `mod_UI\` r-universe 响应解析边界加固**：
  - 后端 r-universe 响应解析仅接受顶层对象或顶层数组中的包对象，不再递归抓取任意嵌套 `Package` 字段。
  - 避免远端响应元数据或非结果对象被误识别为可用于 GitHub 路由的包结果。
  - 补充单元测试覆盖顶层对象、顶层数组和嵌套对象三类解析行为。

- **[2026-06-09 10:01:35 +08:00] `mod_UI\` 存储损坏恢复路径加固**：
  - 设置和历史读取的读取错误统一进入损坏备份恢复流程，非法 UTF-8 不再导致启动加载直接中断。
  - 设置损坏备份继续走敏感字段脱敏路径，历史损坏备份保留错误说明并受备份数量上限清理。
  - 补充单元测试覆盖非法 UTF-8 设置和历史文件的备份恢复行为。

- **[2026-06-09 09:50:40 +08:00] `mod_UI\` 存储文件 UTF-8 读取加固**：
  - 后端存储读取遇到非法 UTF-8 时直接返回错误，不再进行有损字符替换后继续解析。
  - 避免设置、历史等持久化文件在编码损坏时被静默改写或以替换字符参与后续逻辑。
  - 更新单元测试覆盖非法 UTF-8 被拒绝的存储读取行为。

- **[2026-06-09 09:41:00 +08:00] `mod_UI\` 自动路由结果身份校验加固**：
  - 自动脚本生成只接受真实包名匹配或仓库末段精确匹配的检索结果参与路由。
  - 避免相似 GitHub 仓库结果在 `package` 字段同名但 `realName` 和仓库名不匹配时影响安装命令。
  - 补充单元测试覆盖身份不匹配检索结果回退基础安装的行为。

- **[2026-06-09 09:30:26 +08:00] `mod_UI\` 本地包名脚本生成加固**：
  - 后端本地安装类方法对显式 GitHub 仓库输入统一使用仓库末段作为本地包名。
  - URL 安装条件判断继续从归档文件名提取包名，避免条件安装误用 URL 字符串。
  - 补充单元测试覆盖 CRAN、版本查询、Bioconductor 和 URL 条件安装的包名规范化。

- **[2026-06-09 09:18:11 +08:00] `mod_UI\` 显式 GitHub 仓库脚本路由加固**：
  - 自动安装策略在用户输入合法 `owner/repo` 且没有可信检索结果时，直接生成 `remotes::install_github` 命令。
  - 系统检查脚本对显式 GitHub 仓库使用本地包名，避免检查 `owner/repo` 这种非本地包名。
  - 补充单元测试覆盖显式仓库自动路由和系统检查包名规范化。

- **[2026-06-09 09:04:35 +08:00] `mod_UI\` 历史记录写入串行化加固**：
  - 前端历史记录新增最新状态引用和保存队列，复制脚本与删除历史的整表保存按顺序执行。
  - 历史写入会等待启动阶段历史加载完成，避免应用刚打开时复制脚本用空历史覆盖已有记录。
  - 初始化历史加载完成后会先更新内部历史基线，仅在用户尚未触发历史变更时刷新界面列表。

- **[2026-06-09 08:56:22 +08:00] `mod_UI\` 脚本异步状态快照加固**：
  - 前端新增最新脚本引用，所有脚本状态更新同步写入引用，避免异步流程依赖过期 React 闭包。
  - 复制脚本和移除注释流程改为使用最新脚本引用判断当前内容是否仍匹配请求快照。
  - 避免脚本刷新、复制和注释清理并发时旧请求覆盖当前历史状态或脚本内容。

- **[2026-06-09 08:46:44 +08:00] `mod_UI\` 脚本复制快照一致性加固**：
  - 复制脚本流程在开始时固定脚本快照，历史记录构建、保存和剪贴板写入统一使用同一份内容。
  - 如果保存历史期间脚本预览已被自动生成刷新，复制完成后不再用旧脚本对应的历史结果覆盖当前历史状态。
  - 避免脚本自动刷新与复制操作并发时出现历史记录和剪贴板内容不一致。

- **[2026-06-09 08:39:29 +08:00] `mod_UI\` 脚本清理异步回写加固**：
  - 前端移除注释操作接入脚本请求序列号，只允许当前脚本对应的清理结果写回预览。
  - 当用户输入或自动生成导致脚本变化时，较慢的旧清理结果和错误状态会被忽略。
  - 避免手动清理操作与自动脚本生成并发时造成脚本预览回退。

- **[2026-06-09 08:32:18 +08:00] `mod_UI\` 脚本复制事务顺序加固**：
  - 复制脚本前先完成历史记录构建与保存，只有后端确认历史状态可持久化后才写入剪贴板。
  - 避免历史保存失败时脚本已经复制但界面提示复制失败，提升用户可见状态与实际副作用的一致性。
  - 保持保存成功后以后端返回历史列表刷新前端状态。

- **[2026-06-09 08:21:19 +08:00] `mod_UI\` GitHub 仓库 owner 段校验加固**：
  - GitHub 仓库标识改为分别校验 owner 与 repo 段，owner 限制为 GitHub 账户名字符、长度和连字符规则。
  - 保留 repo 段对点号、下划线和连字符的兼容，避免误拒常见仓库名。
  - 扩展脚本逻辑单元测试，覆盖 owner 下划线、点号、首尾连字符和过长 owner 的拒绝行为。

- **[2026-06-09 08:11:57 +08:00] `mod_UI\` 混合 URL 输入解析边界加固**：
  - 普通包名输入行中不再允许夹带 `http://` 或 `https://` URL，避免剥离 URL 后继续生成看似合法的包安装命令。
  - 保留独立安装归档 URL 的既有严格校验路径，混合文本需要用户拆分为明确包名或明确归档 URL。
  - 扩展脚本逻辑单元测试，覆盖混合 URL 文本不会被解析为普通包名并生成命令。

- **[2026-06-09 07:59:45 +08:00] `mod_UI\` 历史保存回写一致性加固**：
  - `save_history` 命令改为返回后端实际清洗并写入的历史记录列表。
  - 复制脚本和删除历史后，前端历史状态改为使用后端返回值刷新，避免保留被后端丢弃或重算的本地记录。
  - 新增存储层单元测试，覆盖保存返回值与写入文件内容一致且元数据被重新计算。

- **[2026-06-09 07:52:28 +08:00] `mod_UI\` 脚本预览异步回写加固**：
  - 前端脚本自动生成请求增加序列号边界，只允许最新一次 `generate_script` 响应更新脚本预览或错误状态。
  - 输入超限时同步推进序列号，避免超限状态被较慢的旧生成结果覆盖。
  - 保持后端脚本生成校验不变，前端状态层只负责防止异步竞态导致的界面状态回退。

- **[2026-06-09 07:44:27 +08:00] `mod_UI\` 设置保存状态一致性加固**：
  - `save_settings` 命令改为返回后端规范化后的公开设置，保存成功后前端状态以持久化结果为准。
  - 前端保存设置后同步刷新代理、CRAN 镜像、全量检索和 Token 配置状态，避免 UI 保留未规范化输入。
  - 新增运行时设置单元测试，覆盖代理补协议、镜像补尾斜杠和 Token 配置标记的公开状态。

- **[2026-06-09 07:27:22 +08:00] `mod_UI\` 外部 URL 显式端口边界加固**：
  - 通用 HTTP/HTTPS URL 规范化新增基于原始 URL authority 的显式端口拒绝，收紧 CRAN 镜像和安装归档 URL 的网络目标形态。
  - GitHub 仓库 URL 与检索 URL 白名单同步拒绝显式端口，避免默认端口被 URL 解析器规范化后绕过边界。
  - 扩展模型层、脚本逻辑和检索单元测试，覆盖镜像、安装 URL、历史命令、GitHub 仓库 URL 和检索 URL 的显式端口拒绝行为。

- **[2026-06-09 07:16:01 +08:00] `mod_UI\` 检索查询参数白名单加固**：
  - r-universe 与 GitHub API 检索 URL 改为按固定顺序逐项校验查询参数，拒绝重复、乱序或额外参数。
  - 扩展网络出口单元测试，覆盖空包名查询、重复查询键和非固定参数顺序拒绝行为。

- **[2026-06-09 07:05:55 +08:00] `mod_UI\` 自动路由候选排序加固**：
  - `choose_best_result` 的真实包名匹配改为大小写不敏感，避免来源返回大小写差异导致候选被错误降级。
  - 新增脚本生成单元测试，覆盖大小写差异下仍优先选择真实包名匹配的检索结果。

- **[2026-06-09 06:55:46 +08:00] `mod_UI\` 损坏备份写入一致性加固**：
  - 损坏设置和历史备份改为复用 `atomic_write`，统一临时文件清理、非普通目标拒绝和原子替换行为。
  - `atomic_write` 回滚备份文件改用唯一文件名，避免目标本身为 `.bak` 时备份路径与目标路径重合。
  - 新增存储单元测试，覆盖已有普通损坏备份被安全覆盖且不遗留 `.tmp` 文件。

- **[2026-06-09 06:49:04 +08:00] `mod_UI\` 前端事件与响应对象净化加固**：
  - 前端新增对象和运行任务 ID 运行时校验，事件载荷不再直接依赖 TypeScript 断言。
  - 检索响应统一净化 `runId`、`results`、`logs`、`stopped` 字段，避免异常返回误写 UI 状态。

- **[2026-06-09 06:45:03 +08:00] `mod_UI\` 前端布尔载荷解析加固**：
  - 前端新增严格布尔解析，后端返回或事件载荷只有真实 `boolean` 类型才会被视为真值。
  - 设置加载、Token 清除返回、检索停止状态和检索结果 `found` 均统一使用运行时净化。

- **[2026-06-09 06:36:44 +08:00] `mod_UI\` GitHub Token 附加范围加固**：
  - `should_attach_github_token` 独立复用检索 URL 白名单，只允许完整合法的 GitHub API 搜索请求附加 Token。
  - 扩展单元测试，覆盖缺少固定查询参数、仓库式查询和空 Token 不会附加 Authorization。

- **[2026-06-09 06:32:05 +08:00] `mod_UI\` 空 DPAPI 凭据载荷加固**：
  - `unprotect_string` 在调用 Windows DPAPI 前拒绝空或全空白的 `dpapi:` 载荷。
  - 新增密钥保护单元测试，覆盖空加密凭据不会进入系统解密调用。

- **[2026-06-09 06:24:26 +08:00] `mod_UI\` 前端输入字节上限对齐加固**：
  - 前端输入和剪贴板粘贴上限改为按 UTF-8 字节数计算，与后端 `validate_input_size` 保持一致。
  - 超限提示从字符改为字节，避免非 ASCII 大输入先进入后端后才失败。

- **[2026-06-09 06:19:56 +08:00] `mod_UI\` 浏览器搜索 URL 白名单加固**：
  - 浏览器搜索 URL 校验从仅限制协议和主机，收紧为固定 `/search` 路径且只允许单一 `q` 参数。
  - 新增单元测试覆盖 Google 非搜索路径、额外查询参数和片段拒绝行为。

- **[2026-06-09 06:13:51 +08:00] `mod_UI\` Bioconductor Git 命令生成加固**：
  - `biocGit` 安装命令生成前增加包名白名单校验，拒绝仓库式路径或非法包名进入固定 Git URL。
  - 新增命令生成单元测试，覆盖非法 `biocGit` 包名不会生成安装命令。

- **[2026-06-09 06:06:48 +08:00] `mod_UI\` 非普通存储目标写入加固**：
  - `atomic_write` 在写入前检查目标路径，存在但不是普通文件时直接拒绝写入。
  - 避免同名目录等异常目标触发重命名流程或生成临时文件。
  - 新增存储层单元测试，覆盖同名目录目标拒绝且不遗留 `.tmp` 文件。

- **[2026-06-09 05:57:56 +08:00] `mod_UI\` 前端浏览器搜索包名预过滤加固**：
  - 浏览器搜索批量打开前增加前端普通包名白名单，限制为 1 到 128 位 ASCII 包名字符。
  - 过滤从 URL 或仓库输入拆出的非法名称，减少无效 `open_package_search` 调用和错误状态噪声。
  - 保持后端 `open_package_search` 为最终安全边界，前端作为用户操作前置过滤。

- **[2026-06-09 05:49:32 +08:00] `mod_UI\` 检索源路径段白名单加固**：
  - CRAN 与 Bioconductor 检索 URL 不再只依赖路径前缀/后缀判断，改为按路径段结构校验。
  - CRAN 要求固定 `/web/packages/{包名}/index.html` 结构，Bioconductor 要求固定 release/版本、类别和 `{包名}.html` 结构。
  - 扩展网络出口单元测试，覆盖 CRAN 额外路径段、GitHub 仓库式包名、Bioconductor 非法类别和非固定 HTML 路径拒绝行为。

- **[2026-06-09 05:36:50 +08:00] `mod_UI\` GitHub Token 字符集校验加固**：
  - 后端 `normalize_token` 收紧为仅接受无内部空白的 ASCII Token，继续允许空 Token 表示保留已有凭据。
  - 首尾粘贴空白会被规范化清理，内部空格、制表或非 ASCII 字符会被拒绝，避免异常 Authorization 头输入进入运行时设置。
  - 新增模型层单元测试，覆盖首尾空白归一化、内部空白和非 ASCII Token 拒绝行为。

- **[2026-06-09 05:30:11 +08:00] `mod_UI\` 存储原子写失败清理加固**：
  - `atomic_write` 在正式文件替换失败或首次重命名失败时主动清理本次生成的 `.tmp` 临时文件。
  - 保持已有备份恢复逻辑不变，减少异常写入失败后的应用数据目录残留。
  - 新增存储层单元测试，覆盖首次重命名失败时不遗留临时文件。

- **[2026-06-09 05:22:00 +08:00] `mod_UI\` 历史保存状态一致性加固**：
  - 复制脚本生成历史记录时，改为后端 `save_history` 成功后再更新前端历史状态。
  - 删除历史记录时同样等待持久化成功后再更新 UI，避免保存失败造成界面状态与磁盘数据不一致。
  - 保持失败时原历史列表不变，并通过现有错误状态提示路径反馈保存失败。

- **[2026-06-09 05:16:23 +08:00] `mod_UI\` GitHub Token 生命周期加固**：
  - 新增 `clear_github_token` Tauri 命令，允许显式清除已保存 Token，同时保留代理、CRAN 镜像和全量检索设置。
  - 设置页在已配置 Token 且输入框为空时提供“清除已保存 Token”操作，避免只能替换不能撤销凭据。
  - 新增后端单元测试，覆盖清除 Token 后其他设置保持不变且公开设置不再显示已配置 Token。

- **[2026-06-09 05:08:37 +08:00] `mod_UI\` 前端事件数据边界加固**：
  - 前端对检索日志、检索结果和历史记录进入 React 状态前增加本地清洗与字段长度上限。
  - 事件和响应数组增加运行时兜底，避免异常载荷类型导致 UI 状态更新失败。
  - 保持后端校验为主边界，前端作为最终展示层防线移除控制字符并限制来源枚举。

- **[2026-06-09 04:59:44 +08:00] `mod_UI\` 检索网络出口白名单加固**：
  - `search.rs` 为 CRAN、Bioconductor、r-universe、GitHub API 与 raw GitHub DESCRIPTION 请求增加集中 URL 白名单校验。
  - 禁止检索客户端自动跟随重定向，并拒绝非 HTTPS、端口、凭据、片段、未知主机和异常查询参数。
  - 新增网络出口范围单元测试，覆盖合法固定服务与 HTTP、凭据、端口、片段、未知主机、异常查询和非固定 raw 路径拒绝行为。

- **[2026-06-09 04:44:40 +08:00] `mod_UI\` 非 UTF-8 存储恢复加固**：
  - 设置与历史文件读取改为按字节上限读取后进行 UTF-8 校验，非法 UTF-8 内容转入既有损坏文件恢复流程。
  - 保持文件大小上限不变，避免小体积损坏文件直接导致初始化读取失败。
  - 新增存储层单元测试，覆盖非法 UTF-8 文件作为可恢复损坏内容处理。

- **[2026-06-09 04:35:50 +08:00] `mod_UI\` 基础历史命令正则缓存加固**：
  - `packageVersion`、`BiocManager::install`、`install_github` 与 `install_git` 历史命令白名单正则改用 `OnceLock` 缓存。
  - 降低历史记录构建和保存清洗路径中重复编译固定正则的开销。
  - 保持历史命令白名单规则不变，继续复用既有合法/非法历史命令测试覆盖行为一致性。

- **[2026-06-09 04:28:05 +08:00] `mod_UI\` 检索 HTML 版本正则缓存加固**：
  - `search.rs` 中 CRAN 与 Bioconductor HTML 版本提取的固定正则改用 `OnceLock` 缓存。
  - 减少多包、多源检索时重复编译正则造成的 CPU 与分配开销。
  - 保持版本提取规则不变，复用既有来源版本解析测试覆盖行为一致性。

- **[2026-06-09 04:19:12 +08:00] `mod_UI\` 腐坏备份保留上限加固**：
  - 配置与历史文件损坏恢复时生成的 `*.corrupt.*.bak` 备份增加每类最多 5 个的保留上限。
  - 清理逻辑只匹配本应用生成的同名普通备份文件，避免误删其他文件或目录。
  - 新增存储层单元测试，覆盖按文件名维度清理和保留非目标文件行为。

- **[2026-06-09 04:00:34 +08:00] `mod_UI\` 固定正则缓存加固**：
  - 输入解析、包名提取、历史版本提取、`install_url` 历史命令和 CRAN 历史命令校验的固定正则改用 `OnceLock` 缓存。
  - 减少脚本生成、输入解析和历史命令解析热路径中的重复正则编译与分配成本。
  - 同步修正一个既有测试断行，使 `cargo fmt --check` 可作为提交前门禁稳定通过。
  - 保持现有输入校验、历史命令白名单和 URL 安全边界不变，复用既有单元测试覆盖行为一致性。

- **[2026-06-09 03:49:46 +08:00] `mod_UI\` 历史 CRAN 命令镜像校验加固**：
  - 历史命令白名单中的 `install.packages` 与 `remotes::install_version` 不再只依赖宽松 HTTPS 正则。
  - 新增 CRAN 历史命令校验路径，捕获 `repos` 后复用 `normalize_cran_mirror_url`，拒绝带查询参数或片段的镜像地址。
  - 新增合法 CRAN 历史命令保留与带敏感查询/片段镜像拒绝单元测试。

- **[2026-06-09 03:38:43 +08:00] `mod_UI\` 前端状态错误文本边界加固**：
  - 前端 `formatError` 增加状态文本清洗，移除控制字符并将错误展示限制在 512 字符内。
  - 对异常对象字符串化过程增加兜底，避免异常对象自身转换失败导致状态更新失败。
  - 外部浏览器搜索失败状态不再拼入原始包名，避免前端绕过时把异常输入回显到状态条。

- **[2026-06-09 03:30:27 +08:00] `mod_UI\` 脚本清理输出边界加固**：
  - `clean_script` IPC 改为调用逻辑层统一 helper，清理注释与空行后再次校验输出脚本大小。
  - 防止接近上限的 LF 脚本在清理时归一化为 CRLF 后超过脚本返回大小限制。
  - 新增普通脚本清理与清理后输出超限拒绝单元测试。

- **[2026-06-09 03:17:02 +08:00] `mod_UI\` 历史命令解析资源边界加固**：
  - `build_history_records` 增加非空非注释行扫描预算，最多扫描 `MAX_HISTORY_RECORDS * 20` 行，避免大量无效短行触发重复历史命令正则匹配。
  - `supported_history_command` 增加命令前缀快速拒绝路径，明显不属于支持命令的行不再进入多条正则校验。
  - 新增历史扫描行数上限与无效历史命令快速拒绝单元测试。

- **[2026-06-09 02:55:18 +08:00] `mod_UI\` 前端搜索状态上限加固**：
  - 前端 `search-log` 与 `search-progress` 实时事件监听增加本地数量上限，日志最多保留 1000 行，结果最多保留 `MAX_PACKAGE_LINES * 16` 条。
  - 搜索完成后的响应覆盖路径同步裁剪结果和日志数组，避免未来事件源变更或异常事件放大 React 状态与渲染成本。
  - 抽出通用有界追加与裁剪 helper，保持实时事件和最终响应使用一致边界。

- **[2026-06-09 02:48:28 +08:00] `mod_UI\` CRAN 镜像配置边界加固**：
  - 新增 CRAN 镜像专用 URL 规范化，统一要求无凭据、无查询参数或片段的 HTTPS 目录 URL，并自动补齐目录尾斜杠。
  - `Settings::normalized` 与脚本生成路径复用同一镜像校验，防止绕过前端时写入或使用带敏感查询参数的镜像地址。
  - 新增镜像 URL 规范化与带查询参数镜像拒绝单元测试。

- **[2026-06-09 02:37:30 +08:00] `mod_UI\` 安装归档 URL 边界加固**：
  - `remotes::install_url` 与 `devtools::install_url` 改用专用安装归档 URL 校验，仅允许无凭据、无查询参数或片段的 HTTPS R 包归档文件。
  - 历史命令白名单同步复用安装归档 URL 校验，避免持久化任意 HTTPS `install_url` 命令。
  - 补充归档 URL 包名提取、合法归档生成、GitHub 页面 URL 与带查询片段 URL 拒绝测试。

- **[2026-06-09 02:15:17 +08:00] `mod_UI\` 搜索日志事件边界加固**：
  - 搜索后端统一清洗 `search-log` 事件消息，移除控制字符、限制单条日志长度，并为空日志提供固定兜底文本。
  - 单次检索日志数组增加数量上限，超出后以固定截断提示占用最后一条，避免外部错误文本或高频状态日志放大前端状态。
  - 新增日志消息清洗与日志数量上限单元测试。

- **[2026-06-09 02:03:54 +08:00] `mod_UI\` 检索进度事件结果字段清洗加固**：
  - 搜索后端在发出 `search-progress` 事件前统一清洗 `SearchResult` 字段，约束包名、版本、仓库、真实名、来源和消息内容。
  - `found_result` 生成路径同步执行来源感知的仓库字段清洗，保留 `biocGit` 的 Bioconductor 版本字段，拒绝不可信 GitHub 仓库 URL。
  - 新增进度事件结果清洗与 `biocGit` 仓库版本保留单元测试。

- **[2026-06-09 01:53:32 +08:00] `mod_UI\` 浏览器搜索错误响应边界加固**：
  - `open_package_search` 的包名校验改为固定错误响应，不再把非法 `packageName` 原值拼入 IPC 错误文本，避免超长输入放大响应体。
  - 抽出浏览器搜索 URL 构造 helper，统一执行包名校验、Google 搜索 URL 构造和 URL 白名单校验。
  - 新增非法包名不回显与合法包名 URL 编码单元测试。

- **[2026-06-09 01:45:44 +08:00] `mod_UI\` 版本字段长度边界加固**：
  - R 包输入解析对请求版本号复用 64 字符上限与安全字符校验，拒绝合法字符但异常超长的版本输入。
  - 检索结果版本清洗改用同一版本边界常量，避免超长版本号进入自动安装路由、脚本预览和条件安装比较。
  - 新增超长请求版本与超长检索结果版本单元测试。

- **[2026-06-09 01:35:43 +08:00] `mod_UI\` 历史保存与 GitHub Token 发送边界加固**：
  - `save_history` 后端新增原始历史记录数量上限，直接 IPC 传入异常大数组时在清洗和写盘前拒绝。
  - GitHub Token 发送判定收紧为仅允许 `https://api.github.com`，防止未来调用点误用 HTTP GitHub API URL 时携带凭据。
  - 新增历史保存数量边界和 HTTP GitHub API 不附加 Token 单元测试。

- **[2026-06-09 01:27:03 +08:00] `mod_UI\` 脚本生成 IPC 参数边界加固**：
  - `generate_script` 后端对安装方式执行白名单与长度校验，非法 method 返回固定错误，不再把攻击性原值拼入错误响应。
  - 对前端传入的检索结果集合增加数量上限，并对结果字段长度进行预筛，避免绕过 UI 时用海量或超大结果放大脚本生成的 CPU、内存和响应体成本。
  - 新增非法 method、超量 results、超大结果字段三类单元测试。

- **[2026-06-09 01:16:36 +08:00] `mod_UI\` 前端 CSP 内联样式兼容加固**：
  - 移除侧边栏进度条的 React 内联 `style` 属性，改用原生 `progress` 元素表达验证进度。
  - 补齐 `progress` 在 WebKit 与 Gecko 下的样式，生产 CSP 无需放宽 `style-src` 即可保持界面进度反馈。

- **[2026-06-09 01:04:19 +08:00] `mod_UI\` 检索停止命令任务绑定加固**：
  - `SearchState` 记录当前运行任务 ID，`stop_search` 必须携带并匹配当前 `runId` 才能取消任务，避免旧前端回调或延迟 IPC 停止新任务。
  - `start_search` 在状态机入口拒绝 0 任务 ID，任务释放时同步清空运行 ID 和取消标志。
  - 前端停止按钮发送当前 active runId，新增陈旧停止请求拒绝与 0 runId 拒绝单元测试。

- **[2026-06-09 00:52:42 +08:00] `mod_UI\` 脚本生成输出上限加固**：
  - `generate_script` 在 Rust 后端生成完成后立即复用脚本大小上限校验，超限时直接返回错误，不再把超大脚本经 IPC 回传前端渲染。
  - 新增超大生成脚本拒绝单元测试，覆盖合法输入规模内由长镜像地址和批量条件安装放大的输出场景。

- **[2026-06-09 00:41:06 +08:00] `mod_UI\` 请求预算耗尽停止语义加固**：
  - 单次检索 HTTP 请求预算耗尽后标记任务停止，后续包和来源不再继续执行，最终响应 `stopped` 会反映该状态。
  - 预算耗尽日志去重，避免达到上限后在同一任务中重复刷出相同停止原因。
  - 新增预算耗尽停止判定单元测试，覆盖用户取消与请求预算耗尽两类停止来源。

- **[2026-06-09 00:19:41 +08:00] `mod_UI\` 单次检索 HTTP 请求预算加固**：
  - 搜索后端新增单次任务 HTTP 请求预算，所有 CRAN、Bioconductor、r-universe、GitHub API 与 DESCRIPTION 请求共享上限，避免大量输入或全量检索放大外部请求数。
  - 请求预算在实际发起网络请求前扣减，超过上限时写入搜索日志并停止后续来源请求，保留已有取消和响应大小限制。
  - 新增请求预算耗尽单元测试，覆盖达到上限后的拒绝行为。

- **[2026-06-09 00:10:12 +08:00] `mod_UI\` 外部浏览器打开限流加固**：
  - `open_package_search` 后端新增 60 秒窗口内最多 30 次打开限制，前端被绕过时仍由 Rust 强制约束外部浏览器调用频率。
  - 限流在 URL 白名单校验通过后、调用系统默认浏览器前执行，避免无效包名消耗配额。
  - 新增限流窗口边界单元测试，覆盖达到上限拒绝和窗口过期后恢复。

## [2026-06-08]

### Added
- **[2026-06-08 23:58:42 +08:00] `mod_UI\` 历史记录持久化白名单加固**：
  - `save_history` 后端不再信任前端传回的历史元数据，保存前基于命令白名单重新派生包名、版本、工具名和安全时间字段。
  - 历史记录仅允许本应用生成的 R 包安装或版本查询命令，拒绝任意命令、动态表达式、HTTP 包源和不符合模板的持久化输入。
  - `build_history_records` 与存储清洗复用同一命令识别逻辑，条件安装脚本仍能保留内部安装命令历史。

- **[2026-06-08 23:38:55 +08:00] `mod_UI\` 代理配置凭据隔离加固**：
  - 后端代理校验拒绝包含用户名、密码、路径、查询参数或片段的代理 URL，仅保留无凭据主机端口形式。
  - 设置文件损坏备份新增 `proxy` 字段脱敏，避免旧配置中的代理凭据进入 `.corrupt.*.bak` 文件。
  - 同步更新设置页提示与 README 安全边界说明，新增代理凭据拒绝与脱敏单元测试。

- **[2026-06-08 23:25:32 +08:00] `mod_UI\` Tauri IPC 权限面最小化加固**：
  - 移除主窗口 capability 中的 `core:default` 默认权限集合，避免额外暴露 path、window、webview、app、image、resources、menu、tray 等未使用核心命令。
  - 仅保留前端实际需要的事件监听、事件取消监听和文本剪贴板读写权限，后端自定义 commands 与 Rust 侧事件发送保持不变。

- **[2026-06-08 23:16:36 +08:00] `mod_UI\` 检索运行时设置合并加固**：
  - `start_search` 在后端合并已保存设置，当前端不回传 GitHub Token 时仍保留已加密保存的 Token 用于 GitHub API 检索。
  - 继续保持 `load_settings` 只返回公开设置视图，避免 Token 明文经 IPC 回流到前端。
  - 新增空 Token 继承已保存 Token、显式 Token 覆盖旧 Token 单元测试，Rust 测试总数提升至 37 项。

- **[2026-06-08 22:59:09 +08:00] `mod_UI\` 检索事件任务隔离加固**：
  - `start_search` 增加非零 `runId`，后端搜索日志、进度事件与最终响应统一携带任务 ID。
  - 前端监听 `search-log` 与 `search-progress` 时只接收当前任务 ID，任务结束后清空活动 ID，避免延迟事件污染已收敛的检索结果。
  - 新增搜索事件序列化单元测试，Rust 测试总数提升至 35 项。

- **[2026-06-08 22:43:51 +08:00] `mod_UI\` 脚本生成 IPC 结果边界加固**：
  - `generate_script` 对前端传回的 `SearchResult` 执行后端归一化，限制来源枚举、包名、版本、仓库、真实包名和消息字段。
  - 自动路由仅使用经过清洗的检索结果，非法 GitHub 仓库、非法版本或未知来源会被忽略并回退基础安装路径。
  - 新增非法检索结果拒绝、合法 GitHub 结果归一化、控制字符版本拒绝单元测试，Rust 测试总数提升至 34 项。

- **[2026-06-08 22:32:22 +08:00] `mod_UI\` 持久化并发写入加固**：
  - 为设置和历史持久化写入增加进程内互斥锁，避免多个 IPC 写入同时移动同一目标文件。
  - 原子写入改为每次使用唯一临时文件名，损坏备份文件名升级为纳秒时间戳加计数器，避免固定 `.tmp` 或 `.corrupt.*.bak` 名称冲突。
  - 保存设置时若已有设置文件损坏或超限则拒绝覆盖，避免空 Token 输入在读取失败时静默清空已保存凭据。
  - 新增唯一文件后缀与原子写入临时文件清理单元测试，Rust 测试总数提升至 31 项。

- **[2026-06-08 22:21:08 +08:00] `mod_UI\` GitHub 仓库与版本元数据边界加固**：
  - 新增 GitHub 仓库归一化逻辑，严格校验 HTTPS、`github.com` 主机、两段式 `owner/repo` 路径，拒绝查询参数、片段、额外路径和伪造 host 字符串。
  - r-universe `RemoteUrl`、显式 GitHub 输入和脚本生成统一复用仓库归一化逻辑，移除基于 `github.com/` 子串的仓库提取。
  - 对远端 HTML、DESCRIPTION 与 JSON 来源的版本字符串增加长度和字符约束，新增 2 项单元测试，Rust 测试总数提升至 29 项。

- **[2026-06-08 22:01:32 +08:00] `mod_UI\` 持久化备份与读取边界加固**：
  - 配置文件损坏备份前脱敏 `githubToken` 与 `githubTokenProtected` 字段，避免旧版明文 Token 或 DPAPI 密文进入 `.corrupt.*.bak`。
  - 为设置文件与历史文件读取增加大小上限，超限时只写入占位备份并回退默认状态，避免异常大 JSON 被一次性载入。
  - 新增正常 JSON 与 malformed JSON 损坏配置脱敏单元测试，Rust 测试总数提升至 27 项。

- **[2026-06-08 21:47:19 +08:00] `mod_UI\` 检索任务状态机加固**：
  - 将检索运行状态与取消标志收束到后端 `SearchState` 守卫中，任务结束时统一清理运行状态和取消令牌。
  - 停止检索仅对正在运行的任务生效，避免空闲状态下残留取消标志影响后续检索。
  - 新增并发启动拒绝、停止后复位、空闲停止无副作用单元测试，Rust 测试总数提升至 25 项。

- **[2026-06-08 21:35:33 +08:00] `mod_UI\` GitHub Token 磁盘加密加固**：
  - 新增 Windows DPAPI 凭据保护模块，`settings.json` 保存 `githubTokenProtected` 加密字段，不再持久化明文 `githubToken`。
  - 读取逻辑兼容旧版明文 `githubToken`，下次保存会迁移为 DPAPI 加密字段；无效或超长加密字段会触发损坏配置备份与默认回退。
  - 增加 DPAPI 加解密、旧明文兼容、加密字段不含明文、非法加密字段拒绝等单元测试，测试总数提升至 22 项。
  - 完成 `cargo test --locked`、`cargo clippy --all-targets --locked -- -D warnings`、`npm run build`、`npm run tauri build -- --no-bundle` 与危险 API / 明文 Token 扫描验证。

- **[2026-06-08 21:11:36 +08:00] `mod_UI\` GitHub Token IPC 暴露面加固**：
  - `load_settings` 改为只返回公开设置视图，前端不再通过 IPC 回读 GitHub Token 明文。
  - 保存设置时若 Token 输入为空则保留已保存 Token，保存后前端立即清空 Token 输入框并仅显示已配置状态。
  - 新增公开设置不含 Token 明文与空 Token 保留旧值单元测试，完成 `cargo test --locked`、`cargo clippy --all-targets --locked -- -D warnings` 和 `npm run tauri build -- --no-bundle` 验证。

- **[2026-06-08 21:01:22 +08:00] `mod_UI\` 包源传输安全加固**：
  - CRAN 镜像和 `devtools::install_url` / `remotes::install_url` 输入强制使用 HTTPS，拒绝明文 HTTP、带凭据或含控制字符的包源地址。
  - 前端安装 URL 自动识别同步收紧为 HTTPS，README 安全边界补充包源传输要求。
  - 新增 HTTPS 包源校验单元测试，完成 `cargo test --locked`、`cargo clippy --all-targets --locked -- -D warnings`、`npm run build` 与 `npm run tauri build -- --no-bundle` 验证。

- **[2026-06-08 20:52:32 +08:00] `mod_UI\` Rust 依赖可复现性加固**：
  - 将 `src-tauri\Cargo.toml` 直接依赖从 Cargo 默认兼容范围改为与 `Cargo.lock` 一致的精确版本。
  - README 验证命令增加 `--locked`，避免测试和 Clippy 在验证时隐式更新 Rust 依赖解析结果。
  - 通过 `cargo update --workspace --locked`、`cargo test --locked`、`cargo clippy --all-targets --locked -- -D warnings`、`npm run build` 与 `npm run tauri build -- --no-bundle` 验证。

- **[2026-06-08 20:43:02 +08:00] `mod_UI\` 前端依赖可复现性加固**：
  - 将 `package.json` 顶层 npm 依赖从 `^` / `~` 范围改为与 `package-lock.json` 一致的精确版本，降低后续安装时的供应链漂移。
  - 同步 `package-lock.json` 根依赖声明，并将 README 首次安装和故障处理命令改为 `npm ci`。
  - 通过 `npm ci --ignore-scripts --audit=false`、`npm run build`、`cargo test`、`cargo clippy --all-targets -- -D warnings`、`npm run tauri build -- --no-bundle` 和 `npm audit --audit-level=moderate` 验证。

- **[2026-06-08 20:33:35 +08:00] `mod_UI\` 安装 URL 与解析失败处理加固**：
  - 包输入解析改为对非空非注释行执行显式失败返回，避免非法输入被静默丢弃后生成误导性空脚本。
  - 对 `devtools::install_url` 与 `remotes::install_url` 的 URL 输入复用后端 URL 规范化校验，拒绝非 HTTP/HTTPS、带凭据或含控制字符的安装地址。
  - 新增 URL 安全校验单元测试，完成 `npm run build`、`cargo test`、`cargo clippy --all-targets -- -D warnings` 与 `npm run tauri build -- --no-bundle` 验证。

- **[2026-06-08 20:22:10 +08:00] `mod_UI\` Tauri 外壳安全策略收紧**：
  - 生产 CSP 移除 `style-src 'unsafe-inline'`，保持脚本、对象、iframe、表单和远程连接默认禁用。
  - 主窗口显式关闭拖放、DevTools，并启用 incognito WebView，减少非必要 WebView 状态面。
  - 增加 `Cross-Origin-Opener-Policy`、`Cross-Origin-Resource-Policy` 与 `X-Content-Type-Options` 响应头。
  - 通过 `cargo test`、`cargo clippy --all-targets -- -D warnings` 和 `npm run tauri build -- --no-bundle` 验证当前 Tauri schema 与发布构建兼容。

- **[2026-06-08 20:13:07 +08:00] `mod_UI\` 边界条件与凭据隔离加固**：
  - 为脚本清理与历史记录提取命令增加后端脚本体积上限，前端同步显示脚本超限提示并禁用高风险操作。
  - 将 HTTP 响应读取改为分块限流，避免服务端缺少 `Content-Length` 时先完整载入超大响应。
  - 将 GitHub Token 附加范围限制为 `api.github.com`，避免凭据随 r-universe 或 raw 内容请求外带。
  - 收紧历史记录持久化字段清洗，限制元数据字段长度并拒绝控制字符。
  - 调整配置与历史 JSON 写入流程，兼容 Windows 已存在目标文件时的替换语义，并保留失败回滚。
  - 新增 2 项 Rust 单元测试，完成 `npm run build`、`cargo test`、`cargo clippy --all-targets -- -D warnings`、`npm run tauri build -- --no-bundle` 和 `npm audit --audit-level=moderate` 验证。

- **[2026-06-08 19:50:41 +08:00] `mod_UI\` 工程加固与启动文档完善**：
  - 重写 `mod_UI\README.md`，补充 Windows 首次启动、日常开发、构建、验证、常见问题、数据位置和安全边界说明。
  - 收紧 Tauri 权限与 CSP：移除前端 `opener` 插件权限，生产环境禁用远程脚本、对象、iframe 和表单提交，仅保留剪贴板读写与受控 Rust 搜索命令。
  - 增加 Rust 后端输入规模限制、包名/GitHub 仓库/CRAN 镜像/代理/Token 校验、HTTP 响应大小限制和外部搜索 URL 白名单。
  - 增强配置与历史持久化容错：损坏 JSON 自动备份并回退默认值，写入采用临时文件替换，历史记录限制数量与命令长度。
  - 增强前端错误处理、输入限制提示、Token 显示切换、批量搜索上限和异步操作失败反馈。
  - Rust 单元测试增加至 11 项，并通过 `npm run build`、`cargo test`、`cargo clippy --all-targets -- -D warnings`、`npm run tauri build -- --no-bundle` 验证。

- **[2026-06-08 19:26:18 +08:00] 新增 OpenCode 依赖风险审计门 Skill**：
  - 在 `.opencode\skills\dependency-risk-audit-gate\SKILL.md` 中新增项目级技能，触发 `npm install`、`pnpm add`、`yarn add`、`pip install`、`poetry add` 等依赖安装场景。
  - 规定安装前必须输出依赖风险审计，覆盖 npm 生命周期脚本、Python 构建钩子、可疑二进制、远程执行、凭据访问和高风险 PowerShell/系统命令特征。
  - 提供允许、需要人工确认、拒绝三类判定标准，并给出 `--ignore-scripts`、`--only-binary=:all:`、`--require-hashes` 等安全替代命令。

- **[2026-06-08 19:14:30 +08:00] 新增独立 Tauri 2 桌面项目 `mod_UI\`**：
  - 使用 React 19、TypeScript、Vite、Tauri 2 与 Rust 建立独立工程，不读取、不修改 `cpp_src\` 源码及旧配置。
  - 新增工作台、检索报告、命令历史和网络设置四个功能视图，支持响应式桌面布局。
  - 在 Rust 后端重构 R 包输入解析、安装命令生成、条件安装、依赖安装、批量系统检查、注释清理与历史记录提取逻辑。
  - 新增 CRAN、Bioconductor Release、Bioconductor 历史版本、r-universe 和 GitHub 多源异步检索，支持快速/全量模式、代理、GitHub Token、任务停止与实时事件回传。
  - 新增剪贴板读写、批量浏览器搜索、CRAN 镜像选择，以及应用数据目录中的独立 JSON 配置和历史持久化。
  - 新增 6 个 Rust 单元测试，并完成 TypeScript 编译、Vite 生产构建、Clippy 严格检查和 Tauri Release 集成构建。

## [2026-06-07]

### Added
- **Bioconductor 3.23 支持**：在历史版本遍历表 `biocVersions` 中增加对最新版 `3.23` 的支持。

### Fixed
- **检索异常与停止控制流加固**：
  - 在 `SearchWorkerThread` 遇到 `InternetOpenW` 会话创建失败时，增加向主窗口投递失败消息机制，消除了界面无响应的静默卡死隐患。
  - 在工作线程因用户停止或结束退出时，向主窗口发送带业务参数的结束消息（停止为 1，初始化失败为 2，正常为 0），主窗口在收到手动停止或失败消息时只刷新状态栏，**禁止自动更新和生成预览脚本**，确保部分结果不会误包装并覆盖原始命令。
- **Bioconductor 版本推断公式纠偏**：
  - 修正了主版本 1、次版本 34 至 48 推断公式存在的 10 个次版本映射偏置 Bug（由 `(pkgMinorVersion - 34) / 2` 纠正为 `(pkgMinorVersion - 34) / 2 + 10`），使其精确指向 3.10 至 3.17，极大缩短探测冗余请求延时。
- **HTML/JSON 解析容错**：
  - 仅当网页提取到真实非空版本号时才置 `anyFound = true`，规避因网页服务正常（HTTP 200）但解析值为空时误拦截后续源回退（GitHub 检索）的控制流 Bug。

## [2026-06-06]

### Audited
- **[2026-06-06 23:55:10 +08:00] cpp_src 检索中断与逻辑完整性审核**：
  - 完成 `cpp_src\` 检索线程、WinINet 句柄、停止状态、异常路径、网络错误分类及 Bioconductor 历史检索逻辑的系统审核。
  - 确认停止路径存在同步 WinINet 调用期间跨线程关闭及重复关闭竞态，网络错误会被误判为“未找到”，手动停止会被错误报告为全量完成。
  - 审核文档保存至 `报告\ai_docs\审核\2026-06-06_审核_cpp_src检索中断与逻辑完整性.md`。
  - 使用 MinGW g++ C++17 带告警参数完成编译验证，构建成功。

### Added
- **新增一键 Chrome 搜索功能**：
  - 在 `resources\resource.h` 中新增按钮 ID `IDC_BTN_CHROME_SEARCH` (222)。
  - 在 `app_window.hpp` 中包含 `<shellapi.h>`。
  - 在 `app_window.cpp` 中新增 “Chrome 搜索” 按钮（IDC_BTN_CHROME_SEARCH），支持提取输入框内的包名，去重后在 Chrome 中一键精准搜索 `R package + 包名`。当打开标签页较多（超过10个）时提供防卡死弹窗二次确认。
  - 修复连续拉起浏览器进程导致标签页丢失的并发冲突问题。通过启用 detached 后台线程并引入 200 毫秒打开延时，确保所有搜索页面均能被稳定加载，且消除了 UI 主线程卡顿隐患。

### Fixed
- **GitHub 模糊匹配精度与大小写纠正机制修复**：
  - 在 `app_window.cpp` 的 `UpdateGeneratedCommand` 函数中，重构了同源（主要是 GitHub）下的最佳匹配选择逻辑，增加 `isExactGithubRepo` 完全相等性判定。当包名与 GitHub 仓库名（不区分大小写）完全相等的仓库存在时，优先匹配该精确仓库（如 `data2intelligence/SpaCET`），不再被 Star 数更多但仅包含包名关键字的候选仓库（如 `edzer/spacetime`）干扰。
  - 修复了因为 `r-universe` 大小写纠正导致原始大写包名在生成指令时失效的问题（如输入大写 `CARD` 却因为纠正为小写 `card` 而在主线程中字符串区分大小写比对失败，导致无法匹配并退回 CRAN 安装）。在 `SearchProgressInfo` 结构体中新增 `realName` 真实包名与 `origPkgName` 原始输入包名，并将“大小写完全严格精确匹配”作为最高优先级判别权重，使得即便 CRAN 存在模糊大小写同名包（如 `card`），工具也能正确匹配并下载到 GitHub 上严格对应大小写的唯一包（如 `YMa-lab/CARD`）。
  - 修复了大小写纠正重试机制由于错误的 `break` 语句导致直接跳出 `while(retrySearch)` 状态机重试循环并直接截断后续检索的 Bug。将 `break` 改为 `continue`，保证大小写纠正后能正确二次触发完整的重试检索。
  - 修复了 GitHub API 发生 403 限流时会针对同一个包向窗口重复投递两遍失败结果（限流提示与未找到提示）的 Bug。在 403 响应投递后将 `anyFound` 置为 `true` 阻断后续兜底投递，确保消息投递的单包原子性。
  - 增加空包名前置过滤防御。在 `SearchWorkerThread` 循环头部加入 `pkgName.empty()` 判定拦截空行，防止无效空请求消耗网络资源。

## [2026-06-03]

### C++ 原生桌面工具稳定性增强与功能优化

- **Bioconductor 版本推断公式修复**：
  - 在 `pkg_logic.hpp` 和 `pkg_logic.cpp` 中重构了 `InferBiocVersion` 联合推断规则，由仅接收次版本号改为接收主、次版本号联合推断。
  - 新增 `ParseMajorVersion` 静态方法提取主版本号。
  - 修正了例如 `GSVA 1.50 -> Bioc 3.18` 和 `GSVA 2.0 -> Bioc 3.21` 的匹配规则，并通过离线测试用例全部校验。

- **WinInet 网络句柄并发安全与超时控制**：
  - 在 `app_window.cpp` 引入了 RAII 句柄管理辅助类 `SafeRequestHandle`，确保在任何异常或分支返回时网络请求句柄都被妥善关闭。
  - 将 `m_hInternet` 和 `m_hActiveRequest` 升级为 `std::atomic<HINTERNET>` 强类型，在 UI 线程的 `IDC_BTN_STOP` 和 `WM_DESTROY` 消息处理中采用原子 `exchange` 取出并关闭句柄，彻底杜绝了并发多线程句柄竞争和双重释放风险。
  - 在 `InternetOpenW` 成功后设置了 30 秒超时选项（连接超时、发送超时、接收超时）。

- **检索模式优化（快速模式 / 全量检索开关）**：
  - 主界面新增复选框 `IDC_CHECK_FULL_SEARCH` (221)，支持勾选是否“全量检索所有源 (包括 GitHub)”。
  - 对 `ShowTabPage` 遍历控件范围扩展至 221 以兼容新控件。
  - 默认情况下（快速模式），若在 CRAN 或 Bioconductor 成功命中包信息，则跳过 GitHub API 查询，以防止大量无效查询导致 GitHub API 403 频率限制。

- **重试状态机控制流重构**：
  - 废除了检索循环中不规范的 `goto RETRY_SEARCH`，引入了清晰的 `while (retrySearch)` 状态机控制流，规范了包名大小写差异纠正重试的逻辑。

- **测试与验证脚本**：
  - 编写了非破坏性编译测试脚本 `cpp_src\build_test.bat`，用于自动化无错编译校验。
  - 在 `报告\ai_codes\bioc_infer_test.cpp` 编写了版本推断公式的离线单元测试，全部测试用例均通过验证。

## [Unreleased]
- 优化 App 窗口自适应响应式断点在双屏转换中的响应式断点（1080px→1200px），为文本工具栏增加垂直滚动功能，使日志高度自适应。
- 引入 Tauri Updater + GitHub Actions/Releases 机制，提供应用更新检查和自动下载安装支持
- **[2026-06-22 14:40:00 +08:00] 设置面板新增输入过滤规则编辑界面**：
  - 新增 `load_input_rules` / `save_input_rules` Tauri IPC 命令
  - SettingsView 新增"输入过滤规则"面板，支持可视化编辑分隔符、引号剥离、c()/list() 剥离、空格分割、注释字符
  - Rust `InputRules` 结构体直接通过 JSON 序列化与前端交互
- **[2026-06-22 14:40:00 +08:00] 设置面板新增安装策略默认值配置**：
  - Settings 新增 `conditional`、`install_dependencies`、`show_remote_version` 三个持久化布尔字段
  - SettingsView 新增"安装策略默认值"面板，可配置条件安装、安装依赖、同步远程版本的默认开关状态
   - App.tsx 工作台初始化时从 settings 读取开关默认值，替代原先的硬编码 `useState(true)`
   - 设置面板策略开关切改时自动持久化（`persistSettings` 支持 Partial overrides），无需手动点"保存设置"
- **[2026-06-30 22:46:48 +08:00] R 包依赖图智能扩展方案**：
  - 新增方案文档 `报告\ai_docs\方案\2026-06-30_方案_R包依赖图智能扩展.md`。
  - 明确依赖图模型、重度/轻度依赖分类、后端解析阶段、前端展示和分阶段落地建议。
## 2026-07-03 00:00:00

- 增强包检测策略：系统检查改为批量包加载检测，输出安装状态、版本、加载状态与错误信息。
- 优化工作台布局：首页安装策略改为摘要卡片，完整策略配置迁移到独立抽屉视图。
## 2026-07-03 22:27:00

- 修复安装策略抽屉迁移后的前端测试定位逻辑，确保安装后验证选项能够正确触发脚本重新生成。
