import { useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { writeText } from "@tauri-apps/plugin-clipboard-manager";
import { PanelHeader } from "./components";
import type { SearchResult } from "./utils";

interface AiChatResult {
  content: string;
  model: string;
  latencyMs: number;
}

interface Props {
  input: string;
  results: SearchResult[];
  logs: string[];
  enabled: boolean;
  settingsBusy?: boolean;
  onStatusChange: (status: string) => void;
  onOpenSettings: () => void;
}

const QUICK_QUESTIONS = [
  "哪些包可以直接安装？",
  "哪些包需要额外处理？",
  "请解释检索失败的主要原因。",
];

export function AiAssistantPanel({
  input,
  results,
  logs,
  enabled,
  onStatusChange,
  onOpenSettings,
}: Props) {
  const [question, setQuestion] = useState("");
  const [loading, setLoading] = useState(false);
  const [answer, setAnswer] = useState<AiChatResult | null>(null);
  const foundCount = results.filter((result) => result.found).length;
  const missingCount = results.filter((result) => !result.found && result.status !== "error").length;
  const errorCount = results.filter((result) => !result.found && result.status === "error").length;
  const dataReady = results.length > 0 || Boolean(input.trim());

  const analyze = async () => {
    setLoading(true);
    try {
      const result = await invoke<AiChatResult>("ai_analyze_search", {
        input,
        results,
        logs: logs.slice(-40),
        question,
      });
      setAnswer(result);
      onStatusChange(`AI 分析完成（${result.latencyMs}ms，模型 ${result.model}）`);
    } catch (error) {
      const message = error instanceof Error ? error.message : String(error);
      onStatusChange(`AI 分析失败：${message}`);
    } finally {
      setLoading(false);
    }
  };

  return (
    <section className="panel ai-panel">
      <div className="ai-panel-header">
        <PanelHeader step="AI" title="检索结果智能分析" meta={enabled ? "模型可读取结果" : "未启用"} />
        {enabled && (
          <button
            type="button"
            className="button primary"
            onClick={() => void analyze()}
            disabled={loading || !dataReady}
          >
            {loading ? "分析中..." : "AI 分析"}
          </button>
        )}
      </div>
      {!enabled ? (
        <div className="ai-disabled">
          <span>AI 助手尚未启用。配置接口与密钥后，可让模型分析缺失包与安装风险。</span>
          <button type="button" className="button ghost" onClick={onOpenSettings}>
            前往设置
          </button>
        </div>
      ) : (
        <>
          <div className="ai-report-summary" aria-label="当前报告摘要">
            <span>报告摘要</span>
            <strong>{results.length} 条结果</strong>
            <small>已找到 {foundCount} · 待处理 {missingCount} · 错误 {errorCount} · 日志 {logs.length} 条</small>
          </div>
          <label className="field compact">
            <span>可选问题</span>
            <input
              value={question}
              onChange={(event) => setQuestion(event.currentTarget.value)}
              placeholder="例如：哪些包需要先安装系统依赖？"
              maxLength={1000}
            />
          </label>
          <div className="ai-quick-questions" aria-label="常用分析问题">
            <span>快速提问</span>
            {QUICK_QUESTIONS.map((prompt) => (
              <button key={prompt} type="button" className="ai-question-chip" onClick={() => setQuestion(prompt)}>
                {prompt}
              </button>
            ))}
          </div>
          {answer ? (
            <div className="ai-answer">
              <div className="ai-answer-meta">
                <span>{answer.model} · {answer.latencyMs}ms</span>
                <div className="ai-answer-actions">
                  <button type="button" className="text-button" onClick={() => setAnswer(null)}>清空</button>
                  <button
                    type="button"
                    className="text-button"
                    onClick={() => {
                      void writeText(answer.content).then(
                        () => onStatusChange("已复制 AI 分析结果"),
                        () => onStatusChange("复制 AI 分析结果失败"),
                      );
                    }}
                  >
                    复制
                  </button>
                </div>
              </div>
              <pre>{answer.content}</pre>
            </div>
          ) : (
            <p className="ai-hint">
              AI 只读取当前检索摘要与最近日志；不会上传 API 密钥。点击“AI 分析”生成建议。
            </p>
          )}
        </>
      )}
    </section>
  );
}
