import { it, expect, vi } from "vitest";
import { render, screen, fireEvent, waitFor, act } from "@testing-library/react";
import { invoke } from "@tauri-apps/api/core";
import { DependencyRetry } from "./DependencyRetry";
import { ReportView } from "./ReportView";
import { FailureDetails } from "./FailureDetails";
import type { DependencyGraph, SearchResult } from "./utils";

vi.mock("@tauri-apps/api/core", () => ({ invoke: vi.fn() }));
const graph: DependencyGraph = { roots: ["demo"], edges: [], nodes: [{ package: "demo", version: "unknown",
  source: "cran", depth: 0, rootPackages: ["demo"], directDependencyCount: 0, heavyDependencyCount: 0,
  status: "unresolved", reason: "超时", repository: "" }],
  summary: { totalNodes: 1, totalEdges: 0, heavyNodes: 0, lightNodes: 0, sharedNodes: 0 } };

it("局部重试只传可序列化图并清洗返回值", async () => {
  vi.mocked(invoke).mockResolvedValue(graph);
  const change = vi.fn();
  render(<DependencyRetry graph={graph} disabled={false} onChange={change} onStatus={vi.fn()} />);
  fireEvent.click(screen.getByText("重试未解析依赖(1)"));
  await waitFor(() => expect(change).toHaveBeenCalledWith(graph));
  const payload = vi.mocked(invoke).mock.calls[0][1];
  expect(() => JSON.stringify(payload)).not.toThrow();
  expect(payload).toMatchObject({ graph });
});

it("成功包不进入失败回填且相同包去重", () => {
  const result = { package: "demo", found: false, status: "timeout", message: "超时" } as SearchResult;
  const retry = vi.fn();
  render(<FailureDetails results={[result, result, { ...result, package: "ok" },
    { ...result, package: "ok", found: true }]} searching={false} onRetry={retry} />);
  fireEvent.click(screen.getByRole("button", { name: "超时 1 重试" }));
  expect(retry).toHaveBeenCalledWith("超时", ["demo"]);
});

it("局部重试后的版本在切换依赖列表后仍保留", async () => {
  const recovered = { ...graph, nodes: [{ ...graph.nodes[0], status: "resolved", version: "2.0" }] };
  vi.mocked(invoke).mockResolvedValue(recovered);
  const changed = vi.fn();
  render(<ReportView results={[]} logs={[]} dependencyGraph={graph} packageCount={1} uniqueFoundCount={0}
    smartSuggestions={[]} searching={false} searchDuration={0} onClearLogs={vi.fn()} onStatusChange={vi.fn()}
    onApplySmartSuggestion={vi.fn()} onRetryMissing={vi.fn()} onDependencyGraphChange={changed} />);
  fireEvent.click(screen.getByText("重试未解析依赖(1)"));
  await waitFor(() => expect(changed).toHaveBeenCalledWith(recovered));
  fireEvent.click(screen.getByRole("button", { name: /依赖清单列表/ }));
  expect(screen.getByText("2.0")).toBeTruthy();
});

it("旧图重试完成不得覆盖新图，停止请求携带当前轮次", async () => {
  let finish!: (value: DependencyGraph) => void;
  vi.mocked(invoke).mockImplementation((command) => command === "retry_dependency_nodes"
    ? new Promise(resolve => { finish = resolve as (value: DependencyGraph) => void; }) : Promise.resolve(true));
  const change = vi.fn();
  const status = vi.fn();
  const view = render(<DependencyRetry graph={graph} disabled={false} onChange={change} onStatus={status} />);
  fireEvent.click(screen.getByText("重试未解析依赖(1)"));
  const calls = vi.mocked(invoke).mock.calls;
  const payload = [...calls].reverse().find(call => call[0] === "retry_dependency_nodes")![1] as { runId: number };
  fireEvent.click(screen.getByText("停止依赖重试"));
  expect(invoke).toHaveBeenCalledWith("stop_search", { runId: payload.runId });
  view.rerender(<DependencyRetry graph={{ ...graph }} disabled={false} onChange={change} onStatus={status} />);
  await act(async () => { finish(graph); });
  expect(change).not.toHaveBeenCalled();
  expect(status).not.toHaveBeenCalled();
});

it.each(["resolve", "reject"] as const)("卸载仅停止本轮并忽略迟到%s", async (completion) => {
  vi.mocked(invoke).mockClear();
  let finish!: (value: DependencyGraph) => void;
  let fail!: (reason: Error) => void;
  vi.mocked(invoke).mockImplementation((command) => command === "retry_dependency_nodes"
    ? new Promise((resolve, reject) => {
      finish = resolve as (value: DependencyGraph) => void;
      fail = reject;
    }) : Promise.resolve(true));
  const change = vi.fn();
  const status = vi.fn();
  const view = render(<DependencyRetry graph={graph} disabled={false} onChange={change} onStatus={status} />);
  fireEvent.click(screen.getByText("重试未解析依赖(1)"));
  const payload = vi.mocked(invoke).mock.calls[0][1] as { runId: number };
  expect(Number.isSafeInteger(payload.runId)).toBe(true);
  view.unmount();
  const stops = vi.mocked(invoke).mock.calls.filter(call => call[0] === "stop_search");
  expect(stops).toEqual([["stop_search", { runId: payload.runId }]]);
  await act(async () => {
    if (completion === "resolve") finish(graph);
    else fail(new Error("本轮请求已取消"));
  });
  expect(change).not.toHaveBeenCalled();
  expect(status).not.toHaveBeenCalled();
});
