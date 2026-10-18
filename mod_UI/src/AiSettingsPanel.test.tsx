import { describe, it, expect, vi, beforeEach } from "vitest";
import "@testing-library/jest-dom";
import { render, screen, fireEvent, waitFor } from "@testing-library/react";
import { AiSettingsPanel } from "./AiSettingsPanel";
import { defaultSettings } from "./types";
import * as tauriCore from "@tauri-apps/api/core";

vi.mock("@tauri-apps/api/core", () => ({ invoke: vi.fn() }));

function createProps() {
  return {
    settings: {
      ...defaultSettings,
      aiEnabled: true,
      aiEndpoint: "http://127.0.0.1:7864/v1",
      aiModel: "hy3",
      aiApiKey: "wbk_demo",
    },
    aiKeyConfigured: true,
    settingsBusy: false,
    onAiEnabledChange: vi.fn(),
    onAiEndpointChange: vi.fn(),
    onAiModelChange: vi.fn(),
    onAiApiKeyChange: vi.fn(),
    onClearAiKey: vi.fn(),
    onSaveSettings: vi.fn(),
    onStatusChange: vi.fn(),
  };
}

describe("AiSettingsPanel", () => {
  beforeEach(() => {
    vi.clearAllMocks();
  });

  it("测试连接成功后展示可用模型并可点击填入", async () => {
    const props = createProps();
    vi.mocked(tauriCore.invoke).mockResolvedValue({
      success: true,
      message: "接口连接成功，发现 2 个模型",
      endpoint: "http://127.0.0.1:7864/v1",
      models: ["hy3", "other-model"],
      latencyMs: 32,
    });
    render(<AiSettingsPanel {...props} />);

    fireEvent.click(screen.getByText("测试连接"));

    await waitFor(() => expect(screen.getByText("连接成功")).toBeInTheDocument());
    expect(tauriCore.invoke).toHaveBeenCalledWith("ai_test_connection");
    expect(screen.getByText("other-model")).toBeInTheDocument();
    fireEvent.click(screen.getByText("other-model"));
    expect(props.onAiModelChange).toHaveBeenCalledWith("other-model");
    expect(props.onStatusChange).toHaveBeenCalledWith(expect.stringContaining("AI 连接成功"));
  });

  it("测试连接失败时显示接口错误", async () => {
    const props = createProps();
    vi.mocked(tauriCore.invoke).mockRejectedValue(new Error("无法连接 AI 接口"));
    render(<AiSettingsPanel {...props} />);

    fireEvent.click(screen.getByText("测试连接"));

    await waitFor(() => expect(screen.getByText("连接失败")).toBeInTheDocument());
    expect(screen.getByText(/无法连接 AI 接口/)).toBeInTheDocument();
    expect(props.onStatusChange).toHaveBeenCalledWith("AI 连接失败：无法连接 AI 接口");
  });

  it("编辑地址、模型与密钥时调用对应回调", () => {
    const props = createProps();
    render(<AiSettingsPanel {...props} />);

    fireEvent.change(screen.getByPlaceholderText("http://127.0.0.1:7864/v1"), {
      target: { value: "https://example.com/v1" },
    });
    fireEvent.change(screen.getByPlaceholderText("hy3"), { target: { value: "hy3-pro" } });
    fireEvent.change(screen.getByPlaceholderText("已保存，留空保持不变"), {
      target: { value: "wbk_new" },
    });

    expect(props.onAiEndpointChange).toHaveBeenCalledWith("https://example.com/v1");
    expect(props.onAiModelChange).toHaveBeenCalledWith("hy3-pro");
    expect(props.onAiApiKeyChange).toHaveBeenCalledWith("wbk_new");
    expect(props.onClearAiKey).toBeDefined();
  });
});
