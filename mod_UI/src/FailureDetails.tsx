import type { SearchResult } from "./utils";

export function failureReason(result: SearchResult) {
  if (result.status === "cancelled") return "cancelled";
  if (result.status === "timeout") return "timeout";
  if (result.status === "rateLimited") return "rateLimited";
  if (result.status === "sizeLimit") return "sizeLimit";
  if (result.status === "parseError") return "parse";
  if (result.status === "notFound") return "notFound";
  return "network";
}

const labels = { cancelled: "已取消", timeout: "超时", rateLimited: "限流", sizeLimit: "读取超限",
  parse: "解析失败", notFound: "未找到", network: "请求错误" };

export function FailureDetails({ results, searching, onRetry }: {
  results: SearchResult[]; searching: boolean; onRetry: (label: string, packages: string[]) => void;
}) {
  const key = (item: SearchResult) => item.source === "github" ? item.package : item.package.toLowerCase();
  const found = new Set(results.filter(item => item.found).map(key));
  const groups = new Map<keyof typeof labels, Set<string>>();
  for (const result of results) {
    if (result.found || found.has(key(result))) continue;
    const reason = failureReason(result);
    const packages = groups.get(reason) ?? new Set<string>();
    if (![...packages].some(item => result.source === "github" ? item === result.package
      : item.toLowerCase() === result.package.toLowerCase())) packages.add(result.package);
    groups.set(reason, packages);
  }
  return groups.size > 0 && <div className="failure-breakdown" aria-label="失败分类摘要">
    <span className="failure-breakdown-title">失败分类</span>
    {[...groups].map(([reason, packages]) => <button type="button" className="failure-chip" key={reason} disabled={searching}
      onClick={() => onRetry(labels[reason], [...packages])}>{labels[reason]} <strong>{packages.size}</strong>
      <small>{searching ? "检索中" : "重试"}</small></button>)}
  </div>;
}
