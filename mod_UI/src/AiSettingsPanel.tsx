import { useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { PanelHeader, Toggle } from "./components";
import type { Settings } from "./types";
import { MAX_AI_KEY_CHARS, MAX_AI_MODEL_CHARS, MAX_RESULT_FIELD_CHARS } from "./utils";

export interface AiConnectionInfo {
  success: boolean;
  message: string;
  endpoint: string;
  models: string[];
  latencyMs: number;
}

interface Props {
  settings: Settings;
  aiKeyConfigured: boolean;
  settingsBusy: boolean;
  settingsDirty?: boolean;
  onAiEnabledChange: (value: boolean) => void;
  onAiEndpointChange: (value: string) => void;
  onAiModelChange: (value: string) => void;
  onAiApiKeyChange: (value: string) => void;
  onSaveSettings: () => void;
  onClearAiKey: () => void;
  onStatusChange: (status: string) => void;
}

export function AiSettingsPanel({
  settings,
  aiKeyConfigured,
  settingsBusy,
  settingsDirty,
  onAiEnabledChange,
  onAiEndpointChange,
  onAiModelChange,
  onAiApiKeyChange,
  onSaveSettings,
  onClearAiKey,
  onStatusChange,
}: Props) {
  const [showKey, setShowKey] = useState(false);
  const [testing, setTesting] = useState(false);
  const [result, setResult] = useState<AiConnectionInfo | null>(null);

  const testConnection = async () => {
    setTesting(true);
    setResult(null);
    try {
      const info = await invoke<AiConnectionInfo>("ai_test_connection");
      setResult(info);
      onStatusChange(info.success ? `AI 连接成功：${info.message}` : `AI 连接失败：${info.message}`);
    } catch (error) {
      const message = error instanceof Error ? error.message : String(error);
      setResult({ success: false, message, endpoint: settings.aiEndpoint, models: [], latencyMs: 0 });
      onStatusChange(`AI 连接失败：${message}`);
    } finally {
      setTesting(false);
    }
  };

  return (
    <section className="panel settings-panel">
      <PanelHeader step="AI" title="AI 助手" meta="OpenAI 兼容接口" />
      <Toggle
        checked={settings.aiEnabled}
        label="启用 AI 助手"
        description="在检索报告页启用 AI 结果分析"
        onChange={onAiEnabledChange}
      />
      <label className="field">
        <span>接口地址</span>
        <small>例如 http://127.0.0.1:7864/v1；HTTP/HTTPS 由你按服务环境选择</small>
        <input
          value={settings.aiEndpoint}
          maxLength={MAX_RESULT_FIELD_CHARS}
          onChange={(event) => onAiEndpointChange(event.currentTarget.value)}
          onBlur={() => onSaveSettings()}
          placeholder="http://127.0.0.1:7864/v1"
        />
      </label>
      <label className="field">
        <span>模型</span>
        <small>测试连接后可点击返回的模型快速填入</small>
        <input
          value={settings.aiModel}
          maxLength={MAX_AI_MODEL_CHARS}
          onChange={(event) => onAiModelChange(event.currentTarget.value)}
          onBlur={() => onSaveSettings()}
          placeholder="hy3"
        />
      </label>
      <label className="field">
        <span>API Key</span>
        <small>{aiKeyConfigured ? "已保存密钥；留空保存会继续保留现有密钥" : "仅保存在本机，并使用 Windows DPAPI 加密"}</small>
        <div className="secret-field">
          <input
            type={showKey ? "text" : "password"}
            value={settings.aiApiKey}
            maxLength={MAX_AI_KEY_CHARS}
            onChange={(event) => onAiApiKeyChange(event.currentTarget.value)}
            placeholder={aiKeyConfigured ? "已保存，留空保持不变" : "wbk_..."}
            autoComplete="off"
            spellCheck={false}
          />
          <button type="button" onClick={() => setShowKey((value) => !value)}>
            {showKey ? "隐藏" : "显示"}
          </button>
        </div>
        {aiKeyConfigured && (
          <button type="button" className="text-button danger-text" onClick={onClearAiKey} disabled={settingsBusy}>
            清除已保存的 AI 密钥
          </button>
        )}
      </label>
      <div className="ai-actions">
        <button type="button" className="button ghost" onClick={() => void testConnection()} disabled={testing}>
          {testing ? "正在测试..." : "测试连接"}
        </button>
        <button type="button" className="button primary" onClick={() => onSaveSettings()} disabled={settingsBusy}>
          {settingsBusy ? "处理中..." : settingsDirty ? "保存设置（有未保存修改）" : "保存设置"}
        </button>
      </div>
      {result && (
        <div className={`ai-test-result ${result.success ? "success" : "error"}`} role="status">
          <strong>{result.success ? "连接成功" : "连接失败"}</strong>
          <span>{result.message}</span>
          {result.latencyMs > 0 && <small>耗时 {result.latencyMs} ms</small>}
          {result.models.length > 0 && (
            <div className="ai-model-chips" aria-label="可用模型">
              {result.models.map((model) => (
                <button
                  key={model}
                  type="button"
                  className={`ai-model-chip ${settings.aiModel === model ? "active" : ""}`}
                  onClick={() => onAiModelChange(model)}
                >
                  {model}
                </button>
              ))}
            </div>
          )}
        </div>
      )}
    </section>
  );
}
