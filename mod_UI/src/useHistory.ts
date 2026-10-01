import { useEffect, useRef, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { writeText } from "@tauri-apps/plugin-clipboard-manager";
import {
  asArray, formatError, mapBounded, sanitizeHistoryRecord,
  MAX_HISTORY_RECORDS, HISTORY_LOAD_WAIT_TIMEOUT_MS,
  type HistoryRecord,
} from "./utils";

type SetStatus = (s: string) => void;

const MAX_HISTORY_IMPORT_BYTES = 5 * 1024 * 1024;

function historyRecordKey(record: HistoryRecord) {
  return JSON.stringify([
    record.command, record.input, record.method, record.conditional,
    record.installDependencies, record.showRemoteVersion,
    record.verifyInstall, record.cranMirror,
  ]);
}

function importRecordId(record: HistoryRecord, knownIds: Set<string>, index: number) {
  const valid = /^[A-Za-z0-9_-]{1,64}$/.test(record.id);
  if (valid && !knownIds.has(record.id)) return record.id;
  const prefix = `import-${Date.now().toString(36)}-${index.toString(36)}`;
  let candidate = prefix;
  let suffix = 1;
  while (knownIds.has(candidate)) {
    candidate = `${prefix}-${suffix}`;
    suffix += 1;
  }
  return candidate;
}

function readHistoryFile(file: File): Promise<string> {
  return new Promise((resolve, reject) => {
    const reader = new FileReader();
    reader.onload = () => resolve(typeof reader.result === "string" ? reader.result : "");
    reader.onerror = () => reject(reader.error ?? new Error("无法读取文件"));
    reader.readAsText(file);
  });
}

export function useHistory(setStatus: SetStatus) {
  const [history, setHistoryState] = useState<HistoryRecord[]>([]);
  const [historySearch, setHistorySearch] = useState("");
  const latestHistoryRef = useRef<HistoryRecord[]>([]);
  const historyActionSeq = useRef(0);
  const historySaveQueue = useRef(Promise.resolve());
  const historyLoadResolveRef = useRef<() => void>(() => undefined);
  const historyLoadReadyRef = useRef<Promise<void> | null>(null);
  if (historyLoadReadyRef.current === null) {
    historyLoadReadyRef.current = new Promise<void>((resolve) => {
      historyLoadResolveRef.current = resolve;
    });
  }

  useEffect(() => {
    let active = true;
    invoke<HistoryRecord[]>("load_history")
      .then((nextHistory) => {
        if (active) {
          const clean = mapBounded(asArray(nextHistory), MAX_HISTORY_RECORDS, sanitizeHistoryRecord);
          latestHistoryRef.current = clean;
          if (historyActionSeq.current === 0) setHistoryState(clean);
        }
      })
      .catch((error) => {
        if (active) setStatus(`历史加载失败: ${formatError(error)}`);
      })
      .finally(() => historyLoadResolveRef.current());
    return () => { active = false; };
  }, [setStatus]);

  function sanitizeHistoryList(nextHistory: unknown): HistoryRecord[] {
    return mapBounded(asArray(nextHistory), MAX_HISTORY_RECORDS, sanitizeHistoryRecord);
  }

  function setHistory(nextHistory: unknown) {
    const clean = sanitizeHistoryList(nextHistory);
    latestHistoryRef.current = clean;
    setHistoryState(clean);
  }


  async function waitForInitialHistoryLoad() {
    return Promise.race([
      historyLoadReadyRef.current?.then(() => true) ?? Promise.resolve(true),
      new Promise<boolean>((resolve) =>
        window.setTimeout(() => resolve(false), HISTORY_LOAD_WAIT_TIMEOUT_MS),
      ),
    ]);
  }

  async function enqueueHistorySave(
    buildNext: (current: HistoryRecord[]) => HistoryRecord[],
  ) {
    historyActionSeq.current += 1;
    const task = historySaveQueue.current.then(async () => {
      const ready = await waitForInitialHistoryLoad();
      if (!ready) {
        setStatus("历史加载等待超时，已使用当前历史继续保存");
      }
      const next = sanitizeHistoryList(buildNext(latestHistoryRef.current));
      const saved = await invoke<HistoryRecord[]>("save_history", { history: next });
      setHistory(saved);
    });
    historySaveQueue.current = task.then(() => undefined, () => undefined);
    await task;
  }

  async function copyHistoryRecord(record: HistoryRecord) {
    const clean = sanitizeHistoryRecord(record);
    if (!clean.command) {
      setStatus("历史命令为空，无法复制");
      return;
    }
    try {
      await writeText(clean.command);
      setStatus(`已复制 ${clean.packageName || "历史命令"}`);
    } catch (error) {
      setStatus(`历史复制失败: ${formatError(error)}`);
    }
  }

  async function deleteHistoryRecord(id: string) {
    try {
      await enqueueHistorySave((current) =>
        current.filter((r) => r.id !== id),
      );
      setStatus("历史记录已删除");
    } catch (error) {
      setStatus(`历史保存失败: ${formatError(error)}`);
    }
  }

  async function deleteHistoryRecords(ids: string[]) {
    if (ids.length === 0) return;
    const drop = new Set(ids);
    try {
      // P1-3: 批量删除只做一次状态过滤 + 单次落盘，
      // 避免逐条删除触发 N 次全量历史序列化与原子写。
      let removed = 0;
      await enqueueHistorySave((current) => {
        const next = current.filter((record) => !drop.has(record.id));
        removed = current.length - next.length;
        return next;
      });
      setStatus(`已删除 ${removed} 条历史记录`);
    } catch (error) {
      setStatus(`历史保存失败: ${formatError(error)}`);
    }
  }

  async function clearAllHistory() {
    try {
      await enqueueHistorySave(() => []);
      setStatus("所有历史记录已清空");
    } catch (error) {
      setStatus(`清空历史失败: ${formatError(error)}`);
    }
  }

  async function importHistoryFile(file: File) {
    if (!file.name.toLowerCase().endsWith(".json")) {
      setStatus("历史导入失败: 请选择 JSON 文件");
      return;
    }
    if (file.size > MAX_HISTORY_IMPORT_BYTES) {
      setStatus("历史导入失败: 文件不能超过 5 MB");
      return;
    }
    try {
      const parsed: unknown = JSON.parse(await readHistoryFile(file));
      if (!Array.isArray(parsed)) {
        setStatus("历史导入失败: JSON 顶层必须是数组");
        return;
      }
      const imported = sanitizeHistoryList(parsed).filter((record) => record.command);
      if (imported.length === 0) {
        setStatus("历史导入失败: 未找到有效命令记录");
        return;
      }
      let addedCount = 0;
      await enqueueHistorySave((current) => {
        const knownRecords = new Set(current.map(historyRecordKey));
        const knownIds = new Set(current.map((record) => record.id).filter(Boolean));
        const added = imported.flatMap((record, index) => {
          const key = historyRecordKey(record);
          if (knownRecords.has(key)) return [];
          knownRecords.add(key);
          const id = importRecordId(record, knownIds, index);
          knownIds.add(id);
          return [{ ...record, id }];
        });
        addedCount = added.length;
        return [...added, ...current];
      });
      const skippedCount = imported.length - addedCount;
      setStatus(`已导入 ${addedCount} 条历史记录${skippedCount ? `，跳过 ${skippedCount} 条重复记录` : ""}`);
    } catch (error) {
      setStatus(`历史导入失败: ${formatError(error)}`);
    }
  }

  return {
    history, historySearch, setHistorySearch,
    sanitizeHistoryList,
    enqueueHistorySave,
    copyHistoryRecord,
    deleteHistoryRecord,
    deleteHistoryRecords,
    clearAllHistory,
    importHistoryFile,
  };
}
