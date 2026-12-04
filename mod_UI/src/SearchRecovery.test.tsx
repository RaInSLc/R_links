import { render, screen, fireEvent, waitFor } from "@testing-library/react";
import { expect, it, vi } from "vitest";
import { invoke } from "@tauri-apps/api/core";
import App from "./App";
import { defaultSettings } from "./types";

vi.mock("@tauri-apps/api/core", () => ({ invoke: vi.fn() }));
vi.mock("@tauri-apps/api/app", () => ({ getVersion: vi.fn().mockResolvedValue("0.2.40") }));
vi.mock("@tauri-apps/api/event", () => ({ listen: vi.fn().mockResolvedValue(() => {}) }));
vi.mock("@tauri-apps/plugin-updater", () => ({ check: vi.fn() }));
vi.mock("@tauri-apps/plugin-clipboard-manager", () => ({ writeText: vi.fn() }));

it("应用级恢复链路：分类按钮只请求目标，保留成功包与原始输入", async () => {
  localStorage.clear();
  let rounds = 0;
  const result = (name: string, status: string) => ({ package: name, requestedVersion: "", latestVersion: "1.0",
    repository: "", realName: name, source: status === "found" ? "cran" : "none", found: status === "found",
    status, stage: "final", message: "展示文本" });
  vi.mocked(invoke).mockImplementation(async (command, args) => {
    if (command === "load_settings") return defaultSettings;
    if (command === "load_history" || command === "load_cached_results") return [];
    if (command === "generate_script") return 'install.packages("completed")';
    if (command === "generate_result_commands") return (args as { results: unknown[] }).results.map(() => "install.packages('completed')");
    if (command === "start_search") {
      rounds += 1;
      return { runId: (args as { runId: number }).runId, stopped: false, logs: [],
        results: rounds === 1 ? [result("completed", "found"), result("retryPkg", "sizeLimit")]
          : [result("retryPkg", "found")] };
    }
    return null;
  });
  render(<App />);
  fireEvent.change(screen.getByLabelText("R 包输入列表"), { target: { value: "completed\nretryPkg" } });
  fireEvent.click(screen.getByRole("button", { name: /开始检索/ }));
  const retry = await screen.findByRole("button", { name: "读取超限 1 重试" });
  fireEvent.click(retry);
  await waitFor(() => expect(rounds).toBe(2));
  await waitFor(() => expect(screen.queryByRole("button", { name: "读取超限 1 重试" })).toBeNull());
  expect(screen.getByText("completed", { selector: "strong.pkg-link" })).toBeTruthy();
  expect(screen.getByText("retryPkg", { selector: "strong.pkg-link" })).toBeTruthy();
  const requests = vi.mocked(invoke).mock.calls.filter(call => call[0] === "start_search");
  expect(requests[1][1]).toMatchObject({ input: "retryPkg" });
  expect(() => JSON.stringify(requests[1][1])).not.toThrow();
  expect(localStorage.getItem("rlinks_input")).toBe("completed\nretryPkg");
});
