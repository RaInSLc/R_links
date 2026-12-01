import { useState, useEffect, useCallback, useMemo, useRef, Fragment } from "react";
import { PanelHeader, EmptyState } from "./components";
import type { HistoryRecord } from "./utils";
import { writeText } from "@tauri-apps/plugin-clipboard-manager";

interface HistoryViewProps {
  history: HistoryRecord[];
  historySearch: string;
  onHistorySearchChange: (value: string) => void;
  onApplyRecord: (record: HistoryRecord) => void;
  onCopyRecord: (record: HistoryRecord) => void;
  onDeleteRecord: (id: string) => void;
  /** 批量删除：一次状态过滤 + 单次落盘，供"删除选中"使用。 */
  onDeleteRecords: (ids: string[]) => void;
  onClearAll: () => void;
  onImportFile: (file: File) => void;
  onStatusChange: (status: string) => void;
}

const HISTORY_PAGE_SIZE = 100;

export function buildHistoryExport(records: HistoryRecord[]): HistoryRecord[] {
  return records.map((record) => ({
    id: record.id,
    command: record.command,
    packageName: record.packageName,
    version: record.version,
    toolName: record.toolName,
    createdAt: record.createdAt,
    input: record.input,
    method: record.method,
    conditional: record.conditional,
    installDependencies: record.installDependencies,
    showRemoteVersion: record.showRemoteVersion,
    verifyInstall: record.verifyInstall,
    cranMirror: record.cranMirror,
  }));
}

export function selectHistoryExport(
  records: HistoryRecord[],
  selectedIds: ReadonlySet<string>,
): HistoryRecord[] {
  return buildHistoryExport(
    selectedIds.size > 0
      ? records.filter((record) => selectedIds.has(record.id))
      : records,
  );
}

export function HistoryView({
  history = [], historySearch = "", onHistorySearchChange = () => {},
  onApplyRecord, onCopyRecord, onDeleteRecord, onDeleteRecords, onClearAll,
  onImportFile, onStatusChange,
}: HistoryViewProps) {
  const [sortBy, setSortBy] = useState<"time" | "name">("time");
  const [selectedIds, setSelectedIds] = useState<Set<string>>(new Set());
  const [histNavIndex, setHistNavIndex] = useState(-1);
  const [page, setPage] = useState(0);
  const importInputRef = useRef<HTMLInputElement>(null);
  const selectAllRef = useRef<HTMLInputElement>(null);

  const parseCreatedAt = (value: string) => {
    const timestamp = Number(value);
    return Number.isFinite(timestamp) ? timestamp : 0;
  };

  const formatHistoryDate = (value: string) => {
    const timestamp = parseCreatedAt(value);
    return timestamp > 0
      ? new Date(timestamp).toLocaleDateString("zh-CN", { year: "numeric", month: "long", day: "numeric" })
      : "未知日期";
  };

  const formatHistoryTime = (value: string) => {
    const timestamp = parseCreatedAt(value);
    return timestamp > 0
      ? new Date(timestamp).toLocaleString("zh-CN", { month: "2-digit", day: "2-digit", hour: "2-digit", minute: "2-digit" })
      : "未知时间";
  };

  const filtered = useMemo(() => {
    const query = (historySearch || "").toLowerCase();
    return history.filter((record) =>
      (record.packageName || "").toLowerCase().includes(query) ||
      (record.toolName || "").toLowerCase().includes(query) ||
      (record.command || "").toLowerCase().includes(query),
    );
  }, [history, historySearch]);

  const sorted = useMemo(() => (
    sortBy === "name"
      ? [...filtered].sort((a, b) => (a.packageName || "").localeCompare(b.packageName || ""))
      : [...filtered].sort((a, b) => parseCreatedAt(b.createdAt) - parseCreatedAt(a.createdAt))
  ), [filtered, sortBy]);

  const pageCount = Math.max(1, Math.ceil(sorted.length / HISTORY_PAGE_SIZE));
  const currentPage = Math.min(page, pageCount - 1);
  const visibleSorted = useMemo(
    () => sorted.slice(currentPage * HISTORY_PAGE_SIZE, (currentPage + 1) * HISTORY_PAGE_SIZE),
    [currentPage, sorted],
  );

  useEffect(() => {
    setHistNavIndex(-1);
    setPage(0);
  }, [filtered, sortBy]);
  useEffect(() => {
    if (page !== currentPage) setPage(currentPage);
  }, [currentPage, page]);
  useEffect(() => {
    const validIds = new Set(history.map((record) => record.id));
    setSelectedIds((current) => {
      const next = new Set([...current].filter((id) => validIds.has(id)));
      return next.size === current.size ? current : next;
    });
  }, [history]);

  const onHistKeydown = useCallback((e: KeyboardEvent) => {
    const tag = (e.target as HTMLElement)?.tagName;
    if (tag === "INPUT" || tag === "TEXTAREA") return;
    if (e.key === "Escape" && (selectedIds.size > 0 || histNavIndex >= 0)) {
      e.preventDefault();
      setSelectedIds(new Set());
      setHistNavIndex(-1);
      return;
    }
    if (visibleSorted.length === 0) return;
    if (e.key === "ArrowDown") { e.preventDefault(); setHistNavIndex((p) => Math.min(p + 1, visibleSorted.length - 1)); }
    else if (e.key === "ArrowUp") { e.preventDefault(); setHistNavIndex((p) => Math.max(p - 1, 0)); }
    else if (e.key === "Enter" && histNavIndex >= 0 && visibleSorted[histNavIndex]) { e.preventDefault(); onApplyRecord(visibleSorted[histNavIndex]); }
  }, [histNavIndex, onApplyRecord, selectedIds.size, visibleSorted]);

  useEffect(() => {
    window.addEventListener("keydown", onHistKeydown);
    return () => window.removeEventListener("keydown", onHistKeydown);
  }, [onHistKeydown]);

  const toggleSelect = (id: string) => {
    setSelectedIds((prev) => {
      const next = new Set(prev);
      if (next.has(id)) next.delete(id);
      else next.add(id);
      return next;
    });
  };

  const selectedResultCount = sorted.filter((record) => selectedIds.has(record.id)).length;
  const allSelected = sorted.length > 0 && selectedResultCount === sorted.length;
  useEffect(() => {
    if (selectAllRef.current) {
      selectAllRef.current.indeterminate = selectedResultCount > 0 && !allSelected;
    }
  }, [allSelected, selectedResultCount]);
  const toggleSelectAll = () => {
    setSelectedIds((current) => {
      const next = new Set(current);
      sorted.forEach((record) => {
        if (allSelected) next.delete(record.id);
        else next.add(record.id);
      });
      return next;
    });
  };

  const deleteSelected = () => {
    if (window.confirm(`确定删除选中的 ${selectedIds.size} 条记录？`)) {
      // P1-3: 走批量删除路径，一次落盘；逐条 onDeleteRecord 接口保留给单条删除。
      void onDeleteRecords([...selectedIds]);
      setSelectedIds(new Set());
    }
  };

  return (
    <section className="panel history-panel">
      <div className="history-panel-header">
        <PanelHeader step="历史" title="最近生成的命令" meta="最多保留 10000 条" />
        <div className="history-toolbar">
          <input
            ref={importInputRef}
            type="file"
            accept="application/json,.json"
            hidden
            onChange={(event) => {
              const file = event.target.files?.[0];
              if (file) onImportFile(file);
              event.target.value = "";
            }}
          />
          <input
            type="text"
            aria-label="搜索历史记录"
            className="history-search-input"
            placeholder="搜索包名、来源或命令..."
            value={historySearch}
            onChange={(e) => onHistorySearchChange(e.target.value)}
          />
          {historySearch && (
            <button
              type="button"
              className="search-clear-btn"
              onClick={() => onHistorySearchChange("")}
              title="清除搜索"
            >
              ✕
            </button>
          )}
          {filtered.length > 0 && (
            <button
              type="button"
              className="button ghost"
              style={{ padding: "4px 10px", fontSize: "11px", height: "30px", minHeight: "auto", whiteSpace: "nowrap" }}
              onClick={() => setSortBy(sortBy === "time" ? "name" : "time")}
              title={sortBy === "time" ? "当前：按时间排序，点击切换为按名称" : "当前：按名称排序，点击切换为按时间"}
            >
              {sortBy === "time" ? "时间↓" : "名称A-Z"}
            </button>
          )}
          <button
            type="button"
            className="button ghost"
            style={{
              padding: "4px 10px",
              fontSize: "11px",
              height: "30px",
              minHeight: "auto",
              whiteSpace: "nowrap",
            }}
            onClick={() => importInputRef.current?.click()}
          >
            导入JSON
          </button>
          {history.length > 0 && (
            <>
              {selectedIds.size > 0 && (
                <>
                  <button
                    type="button"
                    className="button ghost"
                    style={{ padding: "4px 10px", fontSize: "11px", height: "30px", minHeight: "auto", whiteSpace: "nowrap" }}
                    onClick={() => setSelectedIds(new Set())}
                    title="取消全部选择（Esc）"
                  >
                    取消选择({selectedIds.size})
                  </button>
                  <button
                    type="button"
                    className="button ghost danger-text"
                    style={{ padding: "4px 10px", fontSize: "11px", height: "30px", minHeight: "auto", whiteSpace: "nowrap" }}
                    onClick={deleteSelected}
                  >
                    删除选中({selectedIds.size})
                  </button>
                </>
              )}
              <button
                type="button"
                className="button ghost"
                style={{ padding: "4px 10px", fontSize: "11px", height: "30px", minHeight: "auto", whiteSpace: "nowrap" }}
                title={selectedIds.size > 0 ? "复制选中记录的命令" : "复制当前筛选结果的全部命令"}
                onClick={async () => {
                  const source = selectedIds.size > 0 ? history : sorted;
                  const records = selectHistoryExport(source, selectedIds);
                  const cmds = records.map((record) => record.command).filter(Boolean);
                  if (cmds.length === 0) return;
                  try {
                    await writeText(cmds.join("\n"));
                    onStatusChange(`已复制 ${cmds.length} 条历史命令`);
                  } catch (error) {
                    console.warn("复制历史命令失败", error);
                    onStatusChange("复制历史命令失败，请检查剪贴板权限");
                  }
                }}
              >
                {selectedIds.size > 0 ? `复制选中(${selectedIds.size})` : "复制全部"}
              </button>
              <button
                type="button"
                className="button ghost"
                style={{ padding: "4px 10px", fontSize: "11px", height: "30px", minHeight: "auto", whiteSpace: "nowrap" }}
                onClick={() => {
                  const exportData = selectHistoryExport(
                    selectedIds.size > 0 ? history : sorted,
                    selectedIds,
                  );
                  const blob = new Blob([JSON.stringify(exportData, null, 2)], { type: "application/json" });
                  const url = URL.createObjectURL(blob);
                  const a = document.createElement("a");
                  a.href = url;
                  a.download = `r-links-history-${new Date().toISOString().slice(0, 10)}.json`;
                  a.click();
                  URL.revokeObjectURL(url);
                }}
              >
                {selectedIds.size > 0 ? `导出选中(${selectedIds.size})` : "导出JSON"}
              </button>
              <button
                type="button"
                className="button ghost"
                style={{ padding: "4px 10px", fontSize: "11px", height: "30px", minHeight: "auto", whiteSpace: "nowrap" }}
                onClick={() => {
                  if (window.confirm(`确定清空全部 ${history.length} 条历史记录？此操作不可撤销。`)) {
                    onClearAll();
                  }
                }}
              >
                清空全部
              </button>
            </>
          )}
        </div>
      </div>
      {history.length === 0 ? (
        <EmptyState text="复制脚本后，命令会记录在这里" />
      ) : sorted.length === 0 ? (
        <EmptyState text="无匹配的历史记录" hint="尝试修改搜索关键词" />
      ) : (
        <>
          {pageCount > 1 && <div className="result-filter-bar">
            <button type="button" disabled={currentPage === 0} onClick={() => { setPage(currentPage - 1); setHistNavIndex(-1); }}>上一页</button>
            <span>第 {currentPage + 1} / {pageCount} 页，每页 {HISTORY_PAGE_SIZE} 条</span>
            <button type="button" disabled={currentPage + 1 >= pageCount} onClick={() => { setPage(currentPage + 1); setHistNavIndex(-1); }}>下一页</button>
          </div>}
          <div className="history-list">
            <div className="history-select-all-row">
              <label className="history-checkbox-label">
                <input
                  ref={selectAllRef}
                  type="checkbox"
                  checked={allSelected}
                  onChange={toggleSelectAll}
                />
                全选当前结果
              </label>
            </div>
            {visibleSorted.map((record, idx) => {
              const dateStr = record.createdAt ? formatHistoryDate(record.createdAt) : "未知日期";
              const prevDate = idx > 0 && visibleSorted[idx - 1].createdAt ? formatHistoryDate(visibleSorted[idx - 1].createdAt!) : null;
              const showDivider = idx === 0 || dateStr !== prevDate;
              return (
                <Fragment key={record.id}>
                  {showDivider && <div className="history-date-divider">{dateStr}</div>}
                  <article
                    className={`history-item ${selectedIds.has(record.id) ? "selected" : ""} ${histNavIndex === idx ? "nav-selected" : ""}`}
                    onMouseEnter={() => setHistNavIndex(idx)}
                    onDoubleClick={() => onApplyRecord(record)}
                    title="双击应用此记录"
                    style={{ cursor: "pointer" }}
                  >
                    <input
                      type="checkbox"
                      className="history-checkbox"
                      checked={selectedIds.has(record.id)}
                      onChange={() => toggleSelect(record.id)}
                    />
                    <div className="history-main">
                      <div>
                        <strong>{record.packageName || "R 命令"}</strong>
                        <span>{record.toolName}{record.version ? ` · v${record.version}` : ""}</span>
                        {record.createdAt && (
                          <span className="history-time">{formatHistoryTime(record.createdAt)}</span>
                        )}
                      </div>
                      <code>{record.command}</code>
                    </div>
                    <div className="history-actions" onDoubleClick={(event) => event.stopPropagation()}>
                      <button className="text-button" onClick={() => onApplyRecord(record)}>应用</button>
                      <button className="text-button" onClick={() => onCopyRecord(record)}>复制</button>
                      <button className="text-button danger-text" onClick={() => onDeleteRecord(record.id)}>删除</button>
                    </div>
                  </article>
                </Fragment>
              );
            })}
          </div>
        </>
      )}
    </section>
  );
}
