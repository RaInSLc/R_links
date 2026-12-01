import { useEffect, useMemo, useRef, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import "./App.css";
import { useSettings } from "./useSettings";
import { sanitizeImportedInputRules } from "./settingsSanitize";
import { useHistory } from "./useHistory";
import { useSearch } from "./useSearch";
import { useScriptGeneration } from "./useScriptGeneration";
import { AppPages, type AppPagesProps } from "./AppPages";
import { useAppActions } from "./useAppActions";
import { activeInputLineCount, buildInputSmartSuggestions, buildResultSmartSuggestions, classifyInputProfile, countDuplicatePackages, countScriptCommands, formatError, nonEmptyLineBytesExceeds, scriptValueTooLarge, utf8Length, MAX_INPUT_CHARS, MAX_INPUT_LINE_BYTES, MAX_PACKAGE_LINES, type SearchResult } from "./utils";
import { type Ecosystem, type InputRules, type Method, type Settings, type UpdateFailureStage, type UpdateState, type UpdaterConfigInfo, type View, defaultInputRules, defaultSettings } from "./types";
import { classifyUpdateFailure, describeUpdateFailureWithRaw, resolveAppVersion } from "./utils-update";
import { ECOSYSTEM_VALUES, FONT_VALUES, METHOD_VALUES, readEnumPreference, readIntegerPreference, readLineListPreference, readPreference, THEME_VALUES, writePreference } from "./userPreferences";

export function AppContent() {
  const [view, setView] = useState<View>("workspace");
  const [currentTheme, setCurrentTheme] = useState(() => readEnumPreference("theme", THEME_VALUES, "office"));
  const [currentFont, setCurrentFont] = useState(() => readEnumPreference("fontFamily", FONT_VALUES, "modern"));
  const [currentFontSize, setCurrentFontSize] = useState(() => readIntegerPreference("fontSize", 12, 20, 14));
  const [input, setInput] = useState(() => readPreference("rlinks_input", ""));
  const [ecosystem, setEcosystem] = useState<Ecosystem>(() => readEnumPreference("rlinks_ecosystem", ECOSYSTEM_VALUES, "r"));
  const [pipIndex, setPipIndex] = useState(() => readPreference("rlinks_pip_index", defaultSettings.pipIndex));
  const [condaChannels, setCondaChannels] = useState(() => readLineListPreference("rlinks_conda_channels", defaultSettings.condaChannels));
  const [rBinaryMirror, setRBinaryMirror] = useState(() => readPreference("rlinks_r_binary_mirror", "https://packagemanager.posit.co/cran/latest"));
  const [copyWithLineNumbers, setCopyWithLineNumbers] = useState(false);
  const [method, setMethod] = useState<Method>(() => readEnumPreference("rlinks_method", METHOD_VALUES, "auto"));
  const [status, setStatus] = useState("就绪");
  const [checkingUpdate, setCheckingUpdate] = useState(false);
  const [updateState, setUpdateState] = useState<UpdateState>("idle");
  const [updateStage, setUpdateStage] = useState<UpdateFailureStage | null>(null);
  const [updateMessage, setUpdateMessage] = useState("");
  const [appVersion, setAppVersion] = useState("");
  const [updateVersion, setUpdateVersion] = useState("");
  const [updaterConfig, setUpdaterConfig] = useState<UpdaterConfigInfo | null>(null);
  const [inputRules, setInputRules] = useState<InputRules>(defaultInputRules);
  const [inputRulesBusy, setInputRulesBusy] = useState(false);
  const search = useSearch(setStatus);
  const settingsHook = useSettings(setStatus);
  const historyHook = useHistory(setStatus);
  const {
    results, setResults, logs, setLogs, dependencyGraph, searching,
    openingSearchTabs, searchingRef, hasSearchEvidenceRef, paused,
    togglePauseSearch, cancelSearchPackage, searchDuration, stageTimings,
    startSearch, startBinarySearch, startMultiEcosystemSearch, stopSearch,
    openSearchTabs,
  } = search;
  const {
    settings, showToken, setShowToken, tokenConfigured, aiKeyConfigured, settingsBusy, settingsDirty,
    updateSettingsFromUser, replaceSettingsFromUser, acceptSettingValue,
    persistSettings, clearSavedToken, clearSavedAiKey,
  } = settingsHook;
  const {
    history, historySearch, setHistorySearch, sanitizeHistoryList,
    enqueueHistorySave, copyHistoryRecord, deleteHistoryRecord, deleteHistoryRecords,
    clearAllHistory, importHistoryFile,
  } = historyHook;
  // P1 真值源统一：conditional/installDependencies/showRemoteVersion/verifyInstall/parallelInstall
  // 五个开关以 settings 为单一真值源（旧 localStorage rlinks_* 5 键静默废弃，不迁移不删除）。
  // "恢复默认"（replaceSettingsFromUser）整份替换 settings，因此现在能同步覆盖这五个开关。
  const { conditional, installDependencies, showRemoteVersion, verifyInstall, parallelInstall } = settings;
  const updateAndPersistSettings = (update: (current: Settings) => Settings) => {
    let next: Settings | undefined;
    updateSettingsFromUser((current) => (next = update(current)));
    if (next) void persistSettings(next);
  };
  const setConditional = (value: boolean) => updateAndPersistSettings((current) => ({ ...current, conditional: value }));
  const setInstallDependencies = (value: boolean) => updateAndPersistSettings((current) => ({ ...current, installDependencies: value }));
  const setShowRemoteVersion = (value: boolean) => updateAndPersistSettings((current) => ({ ...current, showRemoteVersion: value }));
  const setVerifyInstall = (value: boolean) => updateAndPersistSettings((current) => ({ ...current, verifyInstall: value }));
  const setParallelInstall = (value: boolean) => updateAndPersistSettings((current) => ({ ...current, parallelInstall: value }));
  const latestInputRef = useRef(input); const copyWithLineNumbersRef = useRef(false);
  useEffect(() => { copyWithLineNumbersRef.current = copyWithLineNumbers; }, [copyWithLineNumbers]);
  const packageCount = useMemo(() => activeInputLineCount(input, inputRules), [input, inputRules]);
  const inputProfile = useMemo(() => classifyInputProfile(input, inputRules), [input, inputRules]);
  const inputTooLarge = utf8Length(input) > MAX_INPUT_CHARS || packageCount > MAX_PACKAGE_LINES || nonEmptyLineBytesExceeds(input, MAX_INPUT_LINE_BYTES);
  const smartSuggestions = useMemo(() => buildInputSmartSuggestions(input, inputProfile, method, { verifyInstall, inputRules }), [input, inputProfile, method, verifyInstall, inputRules]);
  const resultSuggestions = useMemo(() => buildResultSmartSuggestions(results, { fullSearch: settings.fullSearch, searching }), [results, settings.fullSearch, searching]);
  const uniqueFoundCount = useMemo(() => new Set(results.filter((result) => result.found).map((result) => result.package)).size, [results]);
  const { script, latestScriptRef, requestSeq, setScript } = useScriptGeneration(
    input, ecosystem, pipIndex, condaChannels, method,
    settings, rBinaryMirror, results, inputTooLarge, setStatus,
  );
  const actions = useAppActions({
    view,
    setView,
    input,
    setInput,
    inputProfile,
    inputRules,
    inputTooLarge,
    method,
    setMethod,
    ecosystem,
    pipIndex,
    rBinaryMirror,
    conditional,
    setConditional,
    installDependencies,
    setInstallDependencies,
    showRemoteVersion,
    setShowRemoteVersion,
    verifyInstall,
    setVerifyInstall,
    settings,
    updateAndPersistSettings,
    searching,
    searchingRef,
    hasSearchEvidenceRef,
    latestInputRef,
    latestScriptRef,
    copyWithLineNumbersRef,
    setLogs,
    setStatus,
    requestSeq,
    setScript,
    startSearch,
    startBinarySearch,
    startMultiEcosystemSearch,
    stopSearch,
    sanitizeHistoryList,
    enqueueHistorySave,
    copyHistoryRecord,
    deleteHistoryRecord,
    clearAllHistory,
    setInputRulesBusy,
  });
  useEffect(() => { writePreference("rlinks_input", input); writePreference("rlinks_method", method); }, [input, method]);
  useEffect(() => {
    // 后端返回的过滤规则必须先在边界处补齐并校验：缺字段的对象会被后续预览逻辑读取，
    // 直接使用会让整个界面落入错误边界（此前只读 separators 才没暴露）。
    invoke<InputRules>("load_input_rules")
      .then((rules) => setInputRules((current) => current === defaultInputRules
        ? sanitizeImportedInputRules(rules, defaultInputRules) : current))
      .catch((error) => setStatus(`过滤规则加载失败: ${formatError(error)}`));
    // 版本号与更新端点都取自真实配置/包元数据，不再硬编码，避免界面版本过期。
    import("@tauri-apps/api/app")
      .then(({ getVersion }) => getVersion())
      .then((value) => setAppVersion(resolveAppVersion(value)))
      .catch(() => setAppVersion(resolveAppVersion("")));
    invoke<UpdaterConfigInfo>("inspect_updater_config")
      .then((info) => setUpdaterConfig(info ?? null))
      .catch(() => setUpdaterConfig(null));
  }, []);
  const initialInput = useRef(input);
  useEffect(() => {
    const requestedInput = initialInput.current;
    if (!requestedInput.trim()) return;
    let active = true;
    invoke<SearchResult[]>("load_cached_results", { input: requestedInput })
      .then((cached) => {
        if (active && latestInputRef.current === requestedInput && cached.length > 0) {
          setResults(cached);
          hasSearchEvidenceRef.current = true;
        }
      })
      .catch(() => {});
    return () => { active = false; };
  }, [setResults, hasSearchEvidenceRef]);
  useEffect(() => {
    document.documentElement.setAttribute("data-theme", currentTheme);
    document.documentElement.setAttribute("data-font", currentFont);
    document.documentElement.style.fontSize = `${currentFontSize}px`;
    writePreference("theme", currentTheme);
    writePreference("fontFamily", currentFont);
    writePreference("fontSize", String(currentFontSize));
  }, [currentTheme, currentFont, currentFontSize]);
  useEffect(() => { document.title = searching && packageCount > 0 ? `R Package Center — 检索中 ${results.filter((r) => r.found).length}/${packageCount}` : results.length ? `R Package Center — ${new Set(results.filter((r) => r.found).map((r) => r.package)).size}/${packageCount} 已验证` : "R Package Center"; }, [searching, packageCount, results]);
  const update = async () => {
    setCheckingUpdate(true); setUpdateState("checking"); setUpdateStage(null); setUpdateMessage("正在检查更新...");
    try {
      const { check } = await import("@tauri-apps/plugin-updater");
      const found = await check({ timeout: 30000, proxy: settings.proxy.trim() || undefined });
      if (!found) {
        setUpdateState("upToDate");
        setUpdateMessage(`当前已是最新版本（v${resolveAppVersion(appVersion)}）`);
        return;
      }
      setUpdateVersion(found.version);
      setUpdateState("available");
      setUpdateMessage(`发现新版本 ${found.version}，正在下载...`);
      let totalBytes = 0;
      let receivedBytes = 0;
      await found.downloadAndInstall(
        (event) => {
          if (event.event === "Started") {
            totalBytes = event.data.contentLength ?? 0;
            setUpdateState("downloading");
          } else if (event.event === "Progress") {
            receivedBytes += event.data.chunkLength;
            const percent = totalBytes > 0 ? Math.min(100, Math.round((receivedBytes / totalBytes) * 100)) : null;
            setUpdateMessage(
              percent === null
                ? `正在下载 v${found.version}（已接收 ${(receivedBytes / 1048576).toFixed(1)} MB）...`
                : `正在下载 v${found.version}（${percent}%）...`,
            );
          } else {
            setUpdateState("installing");
            setUpdateMessage("下载完成，正在安装...");
          }
        },
        // 安装包体积在 4 MB 以上，20 秒的下载超时在慢网络下会必然中断。
        { timeout: 300000 },
      );
      setUpdateState("readyToRestart");
      setUpdateMessage(`已安装 v${found.version}，请关闭并重新打开应用以生效。`);
    } catch (error) {
      const message = formatError(error);
      const stage = classifyUpdateFailure(error);
      // 端点是定位失败层级的关键信息。挂载时的自检可能还没返回（或已被跳过），
      // 因此失败时按需补取一次，保证文案里一定带真实生效的更新源。
      const config = updaterConfig ?? (await invoke<UpdaterConfigInfo>("inspect_updater_config").catch(() => null));
      setUpdaterConfig(config);
      setUpdateStage(stage);
      setUpdateState("error");
      setUpdateMessage(describeUpdateFailureWithRaw({ stage, rawMessage: message, config }));
    } finally {
      setCheckingUpdate(false);
    }
  };
  const checkedProps: AppPagesProps = {
    view, setView, status, searching, packageCount, results, history, historySearch,
    foundCount: uniqueFoundCount,
    onHistorySearchChange: setHistorySearch, onCopyRecord: copyHistoryRecord, onDeleteRecord: deleteHistoryRecord, onDeleteRecords: deleteHistoryRecords, onClearAll: clearAllHistory,
    onImportFile: (file) => { void importHistoryFile(file); },
    summaryProgress: packageCount ? Math.min(100, uniqueFoundCount / packageCount * 100) : 0,
    input, inputTooLarge, inputProfile, method, conditional, installDependencies, parallelInstall, ecosystem, pipIndex, condaChannels, rBinaryMirror,
    showRemoteVersion, verifyInstall, settings, smartSuggestions, script,
    scriptTooLarge: scriptValueTooLarge(script), scriptCommandCount: countScriptCommands(script), duplicateCount: countDuplicatePackages(input, inputRules),
    paused, openingSearchTabs, logs, dependencyGraph, resultSuggestions, searchDuration, stageTimings, inputRules, inputRulesBusy,
    onDependencyGraphChange: search.setDependencyGraph,
    onRetryResults: (packages) => {
      if (searching) return;
      if (ecosystem === "pip" || ecosystem === "conda") {
        void startMultiEcosystemSearch(packages.join("\n"), ecosystem, settings, false, () => setView("report"), true);
        return;
      }
      void startSearch(packages.join("\n"), settings, false, () => setView("report"), () => setMethod("auto"), true);
    },
    tokenConfigured, aiKeyConfigured, showToken, settingsBusy, settingsDirty, currentTheme, currentFont, currentFontSize,
    checkingUpdate, updateState, updateStage, updateMessage, appVersion, updateVersion, updaterConfig,
    copyWithLineNumbers, pinnedMethods: settings.pinnedMethods, ...actions, setStatus, cancelSearchPackage, updateAndPersistSettings,
    onInputChange: actions.acceptInputValue, onPaste: actions.pasteInput, onClear: () => actions.acceptInputValue("", "manual"),
    onOpenSearchTabs: () => { void openSearchTabs(input, inputTooLarge, ecosystem, inputRules); },
    onStopSearch: () => { void stopSearch(); }, onTogglePause: () => { void togglePauseSearch(); }, onMethodChange: setMethod,
    onEcosystemChange: (value) => { setEcosystem(value); writePreference("rlinks_ecosystem", value); },
    onPipIndexChange: (value) => { setPipIndex(value); writePreference("rlinks_pip_index", value); updateAndPersistSettings((current) => ({ ...current, pipIndex: value })); },
    onCondaChannelsChange: (value) => { setCondaChannels(value); writePreference("rlinks_conda_channels", value.join("\n")); updateAndPersistSettings((current) => ({ ...current, condaChannels: value })); },
    onRBinaryMirrorChange: (value) => { setRBinaryMirror(value); writePreference("rlinks_r_binary_mirror", value); },
    onPinnedMethodsChange: (value) => updateAndPersistSettings((current) => ({ ...current, pinnedMethods: value })),
    onApplySmartSuggestion: (suggestion) => { if (suggestion.action === "enableVerify") setVerifyInstall(true); else if (suggestion.value) actions.acceptInputValue(suggestion.value, "manual"); setStatus(`已应用智能建议：${suggestion.title}`); },
    onClearLogs: () => setLogs([]), onStatusChange: setStatus,
    onProxyChange: (value) => acceptSettingValue("proxy", value), onTokenChange: (value) => acceptSettingValue("githubToken", value), onTokenToggle: () => setShowToken((value) => !value), onClearToken: clearSavedToken,
    onAiEnabledChange: (value) => updateAndPersistSettings((current) => ({ ...current, aiEnabled: value })),
    onAiEndpointChange: (value) => acceptSettingValue("aiEndpoint", value),
    onAiModelChange: (value) => acceptSettingValue("aiModel", value),
    onAiApiKeyChange: (value) => acceptSettingValue("aiApiKey", value),
    onClearAiKey: () => { void clearSavedAiKey(); },
    onFullSearchChange: (value) => updateAndPersistSettings((current) => ({ ...current, fullSearch: value })),
    onSearchConcurrencyChange: (value) => updateAndPersistSettings((current) => ({ ...current, searchConcurrency: value })),
    onArchiveGithubMajorGapChange: (value) => updateAndPersistSettings((current) => ({ ...current, archiveGithubMajorGap: value })),
    onUseCacheChange: (value) => updateAndPersistSettings((current) => ({ ...current, useCache: value })),
    onUseFilterChange: (value) => updateAndPersistSettings((current) => ({ ...current, useFilter: value })),
    onMaxCacheEntriesChange: (value) => updateAndPersistSettings((current) => ({ ...current, maxCacheEntries: value })),
    onConditionalChange: setConditional,
    onInstallDependenciesChange: setInstallDependencies,
    onShowRemoteVersionChange: setShowRemoteVersion,
    onVerifyInstallChange: setVerifyInstall,
    onParallelInstallChange: setParallelInstall,
    onCopyWithLineNumbersChange: setCopyWithLineNumbers,
    onCranMirrorChange: (value) => acceptSettingValue("cranMirror", value),
    onPrivateMirrorChange: (value) => acceptSettingValue("privateMirror", value),
    onRLibPathChange: (value) => acceptSettingValue("rLibPath", value),
    onMirrorSelect: (value) => updateAndPersistSettings((current) => ({ ...current, cranMirror: value })),
    onResolveDependenciesChange: (value) => updateAndPersistSettings((current) => ({ ...current, resolveDependencies: value })),
    onIncludeLightDependenciesChange: (value) => updateAndPersistSettings((current) => ({ ...current, includeLightDependencies: value })),
    onMaxDependencyDepthChange: (value) => updateAndPersistSettings((current) => ({ ...current, maxDependencyDepth: value })),
    onMaxDependencyNodesChange: (value) => updateAndPersistSettings((current) => ({ ...current, maxDependencyNodes: value })),
    onSaveSettings: persistSettings, replaceSettingsFromUser, persistSettings,
    onThemeChange: (value) => { if (THEME_VALUES.includes(value as typeof THEME_VALUES[number])) setCurrentTheme(value as typeof THEME_VALUES[number]); },
    onFontChange: (value) => { if (FONT_VALUES.includes(value as typeof FONT_VALUES[number])) setCurrentFont(value as typeof FONT_VALUES[number]); },
    onFontSizeChange: (value) => { if (Number.isInteger(value) && value >= 12 && value <= 20) setCurrentFontSize(value); }, onCheckUpdates: update,
    onClearCache: async () => { try { await invoke("clear_package_cache"); setStatus("包缓存已清除"); } catch (error) { setStatus(`缓存清除失败: ${formatError(error)}`); } },
    onInputRulesChange: setInputRules, onReplaceInputRules: (next) => { setInputRules(next); void actions.saveInputRules(next); },
    uniqueFoundCount,
    onExportDiagnostics: async () => {
      try {
        // 更新链路跨 Release 清单、签名密钥、capabilities 与本地网络四层，
        // 因此把阶段、端点、公钥与版本一并导出，而不是只留一句状态文案。
        const content = await invoke<string>("export_diagnostics", {
          updateStatus: {
            state: updateState,
            failureStage: updateStage,
            message: updateMessage,
            currentVersion: resolveAppVersion(appVersion),
            targetVersion: updateVersion || null,
            endpoints: updaterConfig?.endpoints ?? [],
            pubkeyKeyId: updaterConfig?.pubkeyKeyId ?? null,
          },
        });
        const url = URL.createObjectURL(new Blob([content], { type: "application/json;charset=utf-8" }));
        const anchor = document.createElement("a"); anchor.href = url; anchor.download = "diagnostics.json"; anchor.click(); URL.revokeObjectURL(url);
        setStatus("诊断信息已导出");
      } catch (error) { setStatus(`诊断导出失败: ${formatError(error)}`); }
    },
  };
  return <AppPages {...checkedProps} />;
}
