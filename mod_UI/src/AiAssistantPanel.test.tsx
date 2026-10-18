import { describe, it, expect, vi, beforeEach } from "vitest";
import "@testing-library/jest-dom";
import { render, screen, fireEvent, waitFor } from "@testing-library/react";
import { AiAssistantPanel } from "./AiAssistantPanel";
import * as tauriCore from "@tauri-apps/api/core";

vi.mock("@tauri-apps/api/core", () => ({ invoke: vi.fn() }));
vi.mock("@tauri-apps/plugin-clipboard-manager", () => ({ writeText: vi.fn() }));

const results = [{
  package: "dplyr",
  requestedVersion: "",
  latestVersion: "1.1.4",
  repository: "https://cran.r-project.org",
  realName: "dplyr",
  source: "cran",
  found: true,
  message: "验证成功",
}];

describe("AiAssistantPanel", () => {
  beforeEach(() => {
    vi.clearAllMocks();
  });

  it("启用后可分析检索结果并展示模型回答", async () => {
    vi.mocked(tauriCore.invoke).mockResolvedValue({
      content: "## 结论\n- dplyr 可以直接安装",
      model: "hy3",
      latencyMs: 120,
    });
    const onStatusChange = vi.fn();
    render(
      <AiAssistantPanel
        input="dplyr"
        results={results}
        logs={["命中 CRAN"]}
        enabled
        onStatusChange={onStatusChange}
        onOpenSettings={vi.fn()}
      />,
    );

    fireEvent.click(screen.getByText("AI 分析"));

    await waitFor(() => expect(screen.getByText(/dplyr 可以直接安装/)).toBeInTheDocument());
    expect(tauriCore.invoke).toHaveBeenCalledWith("ai_analyze_search", {
      input: "dplyr",
      results,
      logs: ["命中 CRAN"],
      question: "",
    });
    expect(onStatusChange).toHaveBeenCalledWith(expect.stringContaining("AI 分析完成"));
  });

  it("未启用时显示配置入口", () => {
    const onOpenSettings = vi.fn();
    render(
      <AiAssistantPanel
        input=""
        results={[]}
        logs={[]}
        enabled={false}
        onStatusChange={vi.fn()}
        onOpenSettings={onOpenSettings}
      />,
    );

    fireEvent.click(screen.getByText("前往设置"));
    expect(onOpenSettings).toHaveBeenCalledOnce();
    expect(screen.queryByText("AI 分析")).not.toBeInTheDocument();
  });

  it("分析失败时通过状态栏反馈", async () => {
    vi.mocked(tauriCore.invoke).mockRejectedValue(new Error("AI 助手未启用"));
    const onStatusChange = vi.fn();
    render(
      <AiAssistantPanel
        input="dplyr"
        results={results}
        logs={[]}
        enabled
        onStatusChange={onStatusChange}
        onOpenSettings={vi.fn()}
      />,
    );

    fireEvent.click(screen.getByText("AI 分析"));

    await waitFor(() => expect(onStatusChange).toHaveBeenCalledWith("AI 分析失败：AI 助手未启用"));
  });

  it("显示报告摘要并支持快速提问", async () => {
    vi.mocked(tauriCore.invoke).mockResolvedValue({ content: "需要额外处理", model: "hy3", latencyMs: 80 });
    render(
      <AiAssistantPanel
        input="dplyr\nunknown_pkg"
        results={[...results, { ...results[0], package: "unknown_pkg", found: false, status: "missing" }]}
        logs={["检索完成"]}
        enabled
        onStatusChange={vi.fn()}
        onOpenSettings={vi.fn()}
      />,
    );

    expect(screen.getByText("2 条结果")).toBeInTheDocument();
    fireEvent.click(screen.getByRole("button", { name: "哪些包需要额外处理？" }));
    fireEvent.click(screen.getByText("AI 分析"));

    await waitFor(() => expect(tauriCore.invoke).toHaveBeenCalledWith("ai_analyze_search", expect.objectContaining({
      question: "哪些包需要额外处理？",
    })));
  });
});
