import { describe, expect, it } from "vitest";
import { sanitizeSearchResult } from "./utils-sanitize";
import { failureReason } from "./FailureDetails";
import { isErrorResult, isPlainMissingResult } from "./reportUtils";

describe("失败状态跨层契约", () => {
  it("显式普通错误不得被展示消息重新分类", () => {
    const result = sanitizeSearchResult({ package: "demo", found: false, status: "error",
      message: "解析 UTF-8 429 超过大小限制" });
    expect(failureReason(result)).toBe("network");
    expect(result.status).toBe("error");
  });
  it.each([
    ["cancelled", "cancelled"], ["sizeLimit", "sizeLimit"], ["parseError", "parse"],
    ["timeout", "timeout"], ["rateLimited", "rateLimited"],
  ])("%s清洗、分类及筛选一致", (status, reason) => {
    const result = sanitizeSearchResult({ package: "demo", found: false, status, message: "无关展示文字" });
    expect(result.status).toBe(status);
    expect(failureReason(result)).toBe(reason);
    expect(isPlainMissingResult(result)).toBe(false);
    expect(isErrorResult(result)).toBe(true);
    expect(() => JSON.stringify(result)).not.toThrow();
  });
});
