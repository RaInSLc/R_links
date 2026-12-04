import { useEffect, useRef, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { nextSearchRunId, sanitizeSearchResponse, type DependencyGraph } from "./utils";

export function DependencyRetry({ graph, disabled, onChange, onStatus }: {
  graph: DependencyGraph; disabled: boolean;
  onChange: (graph: DependencyGraph) => void; onStatus: (message: string) => void;
}) {
  const [pending, setPending] = useState(false);
  const current = useRef(graph);
  const run = useRef<number | null>(null);
  const mounted = useRef(true);
  useEffect(() => {
    mounted.current = true;
    return () => {
      mounted.current = false;
      if (run.current !== null) void invoke("stop_search", { runId: run.current }).catch(() => {});
    };
  }, []);
  current.current = graph;
  const unresolved = graph.nodes.filter(node => node.status === "unresolved").length;
  async function retry() {
    if (pending || disabled) return;
    const original = graph;
    const runId = nextSearchRunId();
    run.current = runId;
    setPending(true);
    try {
      const recovered = await invoke<DependencyGraph>("retry_dependency_nodes", {
        runId, graph,
      });
      if (mounted.current && current.current === original) {
        const clean = sanitizeSearchResponse({ dependencyGraph: recovered }).dependencyGraph;
        if (!clean) throw new Error("依赖图无效");
        onChange(clean);
        onStatus("依赖元数据局部重试完成，原根与关系保留");
      }
    } catch { if (mounted.current && current.current === original) onStatus("依赖局部重试失败，请查看当前任务状态后重试"); }
    finally { run.current = null; if (mounted.current) setPending(false); }
  }
  return unresolved > 0 && <>
    <button className="button ghost" disabled={disabled || pending}
      onClick={() => { void retry(); }}>{pending ? "依赖重试中…" : `重试未解析依赖(${unresolved})`}</button>
    {pending && <button onClick={() => {
      void invoke("stop_search", { runId: run.current }).catch(() => onStatus("停止依赖重试失败"));
    }}>停止依赖重试</button>}
  </>;
}
