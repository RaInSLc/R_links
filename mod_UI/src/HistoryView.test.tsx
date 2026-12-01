import { beforeEach, describe, it, expect, vi } from "vitest";
import "@testing-library/jest-dom";
import { render, screen, fireEvent, waitFor } from "@testing-library/react";
import { buildHistoryExport, HistoryView, selectHistoryExport } from "./HistoryView";
import { writeText } from "@tauri-apps/plugin-clipboard-manager";

// Mock @tauri-apps/plugin-clipboard-manager
vi.mock("@tauri-apps/plugin-clipboard-manager", () => ({
  writeText: vi.fn(),
}));

describe("HistoryView", () => {
  beforeEach(() => {
    vi.clearAllMocks();
  });

  const mockHistory = [
    {
      id: "1",
      packageName: "dplyr",
      version: "1.1.4",
      toolName: "RLinks",
      command: "install.packages('dplyr')",
      createdAt: "2026-07-11T10:00:00Z",
    },
    {
      id: "2",
      packageName: "tidyr",
      version: "1.3.1",
      toolName: "RLinks",
      command: "install.packages('tidyr')",
      createdAt: "2026-07-11T10:05:00Z",
    },
  ];

  it("renders history records correctly", () => {
    const { container } = render(
      <HistoryView
        history={mockHistory}
        historySearch=""
        onHistorySearchChange={() => {}}
        onApplyRecord={() => {}}
        onCopyRecord={() => {}}
        onDeleteRecord={() => {}}
        onDeleteRecords={() => {}}
        onClearAll={() => {}}
        onImportFile={() => {}}
        onStatusChange={() => {}}
      />
    );

    expect(screen.getByText("dplyr")).toBeInTheDocument();
    expect(screen.getByText("tidyr")).toBeInTheDocument();
    expect(screen.getByRole("textbox", { name: "搜索历史记录" })).toBeInTheDocument();
    expect(container.querySelector(".history-panel-header")).toBeInTheDocument();
    expect(container.querySelector(".history-toolbar")).toBeInTheDocument();
  });

  it("filters records based on search input", () => {
    render(
      <HistoryView
        history={mockHistory}
        historySearch="dplyr"
        onHistorySearchChange={() => {}}
        onApplyRecord={() => {}}
        onCopyRecord={() => {}}
        onDeleteRecord={() => {}}
        onDeleteRecords={() => {}}
        onClearAll={() => {}}
        onImportFile={() => {}}
        onStatusChange={() => {}}
      />
    );

    expect(screen.getByText("dplyr")).toBeInTheDocument();
    expect(screen.queryByText("tidyr")).not.toBeInTheDocument();
  });

  it("calls onDeleteRecord when delete button is clicked", () => {
    const handleDelete = vi.fn();
    render(
      <HistoryView
        history={mockHistory}
        historySearch=""
        onHistorySearchChange={() => {}}
        onApplyRecord={() => {}}
        onCopyRecord={() => {}}
        onDeleteRecord={handleDelete}
        onDeleteRecords={() => {}}
        onClearAll={() => {}}
        onImportFile={() => {}}
        onStatusChange={() => {}}
      />
    );

    const deleteBtns = screen.getAllByText("删除");
    fireEvent.click(deleteBtns[0]);
    expect(handleDelete).toHaveBeenCalledWith("1");
  });

  it("does not apply a record when action buttons are double-clicked", () => {
    const onApplyRecord = vi.fn();
    const onCopyRecord = vi.fn();
    const onDeleteRecord = vi.fn();
    render(
      <HistoryView
        history={mockHistory}
        historySearch=""
        onHistorySearchChange={() => {}}
        onApplyRecord={onApplyRecord}
        onCopyRecord={onCopyRecord}
        onDeleteRecord={onDeleteRecord}
        onDeleteRecords={() => {}}
        onClearAll={() => {}}
        onImportFile={() => {}}
        onStatusChange={() => {}}
      />
    );

    const copyButton = screen.getAllByText("复制")[0];
    const deleteButton = screen.getAllByText("删除")[0];
    fireEvent.click(copyButton);
    fireEvent.click(copyButton);
    fireEvent.doubleClick(copyButton);
    fireEvent.click(deleteButton);
    fireEvent.click(deleteButton);
    fireEvent.doubleClick(deleteButton);

    expect(onCopyRecord).toHaveBeenCalledTimes(2);
    expect(onDeleteRecord).toHaveBeenCalledTimes(2);
    expect(onApplyRecord).not.toHaveBeenCalled();
  });

  it("calls onClearAll when clear all is clicked and confirmed", () => {
    vi.spyOn(window, "confirm").mockImplementation(() => true);
    const handleClearAll = vi.fn();
    render(
      <HistoryView
        history={mockHistory}
        historySearch=""
        onHistorySearchChange={() => {}}
        onApplyRecord={() => {}}
        onCopyRecord={() => {}}
        onDeleteRecord={() => {}}
        onDeleteRecords={() => {}}
        onClearAll={handleClearAll}
        onImportFile={() => {}}
        onStatusChange={() => {}}
      />
    );

    fireEvent.click(screen.getByText("清空全部"));
    expect(handleClearAll).toHaveBeenCalled();
  });

  it("renders safely when historySearch is undefined", () => {
    render(
      <HistoryView
        history={mockHistory}
        historySearch={undefined as any}
        onHistorySearchChange={() => {}}
        onApplyRecord={() => {}}
        onCopyRecord={() => {}}
        onDeleteRecord={() => {}}
        onDeleteRecords={() => {}}
        onClearAll={() => {}}
        onImportFile={() => {}}
        onStatusChange={() => {}}
      />
    );

    expect(screen.getByText("dplyr")).toBeInTheDocument();
  });

  it("passes the selected JSON file to the import callback", () => {
    const handleImport = vi.fn();
    const { container } = render(
      <HistoryView
        history={mockHistory}
        historySearch=""
        onHistorySearchChange={() => {}}
        onApplyRecord={() => {}}
        onCopyRecord={() => {}}
        onDeleteRecord={() => {}}
        onDeleteRecords={() => {}}
        onClearAll={() => {}}
        onImportFile={handleImport}
        onStatusChange={() => {}}
      />
    );
    const file = new File(["[]"], "history.json", { type: "application/json" });
    const input = container.querySelector('input[type="file"]') as HTMLInputElement;

    fireEvent.change(input, { target: { files: [file] } });

    expect(handleImport).toHaveBeenCalledWith(file);
  });

  it("exports all fields required to restore a history task", () => {
    const record = {
      ...mockHistory[0],
      input: "dplyr\ntidyr",
      method: "github" as const,
      conditional: false,
      installDependencies: true,
      showRemoteVersion: false,
      verifyInstall: true,
      cranMirror: "https://cloud.r-project.org",
    };

    expect(buildHistoryExport([record])).toEqual([record]);
  });

  it("exports only selected records when a selection exists", () => {
    expect(selectHistoryExport(mockHistory, new Set(["2"]))).toEqual([mockHistory[1]]);
    expect(selectHistoryExport(mockHistory, new Set())).toEqual(mockHistory);
  });

  it("keeps selected records exportable when they are outside the current filter", () => {
    const filtered = [mockHistory[0]];
    const source = new Set(["2"]).size > 0 ? mockHistory : filtered;

    expect(selectHistoryExport(source, new Set(["2"]))).toEqual([mockHistory[1]]);
  });

  it("clears selections for records removed from history", () => {
    const props = {
      historySearch: "",
      onHistorySearchChange: () => {},
      onApplyRecord: () => {},
      onCopyRecord: () => {},
      onDeleteRecord: () => {},
      onDeleteRecords: () => {},
      onClearAll: () => {},
      onImportFile: () => {},
      onStatusChange: () => {},
    };
    const { rerender } = render(<HistoryView {...props} history={mockHistory} />);
    fireEvent.click(screen.getAllByRole("checkbox")[1]);
    expect(screen.getByText("导出选中(1)")).toBeInTheDocument();

    rerender(<HistoryView {...props} history={[mockHistory[1]]} />);

    expect(screen.getByText("导出JSON")).toBeInTheDocument();
  });

  it("copies selected commands and reports success", async () => {
    vi.mocked(writeText).mockResolvedValue(undefined);
    const onStatusChange = vi.fn();
    render(
      <HistoryView
        history={mockHistory}
        historySearch=""
        onHistorySearchChange={() => {}}
        onApplyRecord={() => {}}
        onCopyRecord={() => {}}
        onDeleteRecord={() => {}}
        onDeleteRecords={() => {}}
        onClearAll={() => {}}
        onImportFile={() => {}}
        onStatusChange={onStatusChange}
      />
    );
    fireEvent.click(screen.getAllByRole("checkbox")[2]);

    fireEvent.click(screen.getByText("复制选中(1)"));

    expect(writeText).toHaveBeenCalledWith("install.packages('tidyr')");
    await waitFor(() => expect(onStatusChange).toHaveBeenCalledWith("已复制 1 条历史命令"));
  });

  it("reports clipboard failures when copying history commands", async () => {
    vi.mocked(writeText).mockRejectedValue(new Error("denied"));
    vi.spyOn(console, "warn").mockImplementation(() => {});
    const onStatusChange = vi.fn();
    render(
      <HistoryView
        history={mockHistory}
        historySearch="dplyr"
        onHistorySearchChange={() => {}}
        onApplyRecord={() => {}}
        onCopyRecord={() => {}}
        onDeleteRecord={() => {}}
        onDeleteRecords={() => {}}
        onClearAll={() => {}}
        onImportFile={() => {}}
        onStatusChange={onStatusChange}
      />
    );

    fireEvent.click(screen.getByText("复制全部"));

    await waitFor(() => expect(onStatusChange).toHaveBeenCalledWith("复制历史命令失败，请检查剪贴板权限"));
  });

  it("preserves hidden selections when toggling all filtered records", () => {
    const props = {
      onHistorySearchChange: () => {},
      onApplyRecord: () => {},
      onCopyRecord: () => {},
      onDeleteRecord: () => {},
      onDeleteRecords: () => {},
      onClearAll: () => {},
      onImportFile: () => {},
      onStatusChange: () => {},
    };
    const { rerender } = render(<HistoryView {...props} history={mockHistory} historySearch="" />);
    fireEvent.click(screen.getAllByRole("checkbox")[1]);
    expect(screen.getByText("复制选中(1)")).toBeInTheDocument();

    rerender(<HistoryView {...props} history={mockHistory} historySearch="tidyr" />);
    fireEvent.click(screen.getByLabelText("全选当前结果"));
    expect(screen.getByText("复制选中(2)")).toBeInTheDocument();

    fireEvent.click(screen.getByLabelText("全选当前结果"));
    expect(screen.getByText("复制选中(1)")).toBeInTheDocument();
  });

  it("shows an indeterminate state when some visible records are selected", () => {
    render(
      <HistoryView
        history={mockHistory}
        historySearch=""
        onHistorySearchChange={() => {}}
        onApplyRecord={() => {}}
        onCopyRecord={() => {}}
        onDeleteRecord={() => {}}
        onDeleteRecords={() => {}}
        onClearAll={() => {}}
        onImportFile={() => {}}
        onStatusChange={() => {}}
      />
    );
    fireEvent.click(screen.getAllByRole("checkbox")[1]);

    expect((screen.getByLabelText("全选当前结果") as HTMLInputElement).indeterminate).toBe(true);
  });

  it("clears all selections from the explicit cancel button", () => {
    render(
      <HistoryView
        history={mockHistory}
        historySearch=""
        onHistorySearchChange={() => {}}
        onApplyRecord={() => {}}
        onCopyRecord={() => {}}
        onDeleteRecord={() => {}}
        onDeleteRecords={() => {}}
        onClearAll={() => {}}
        onImportFile={() => {}}
        onStatusChange={() => {}}
      />
    );
    fireEvent.click(screen.getAllByRole("checkbox")[1]);

    fireEvent.click(screen.getByText("取消选择(1)"));

    expect(screen.queryByText("复制选中(1)")).not.toBeInTheDocument();
    expect(screen.getByText("复制全部")).toBeInTheDocument();
  });

  it("clears selections with Escape outside input fields", () => {
    render(
      <HistoryView
        history={mockHistory}
        historySearch=""
        onHistorySearchChange={() => {}}
        onApplyRecord={() => {}}
        onCopyRecord={() => {}}
        onDeleteRecord={() => {}}
        onDeleteRecords={() => {}}
        onClearAll={() => {}}
        onImportFile={() => {}}
        onStatusChange={() => {}}
      />
    );
    fireEvent.click(screen.getAllByRole("checkbox")[1]);

    fireEvent.keyDown(window, { key: "Escape" });

    expect(screen.getByText("复制全部")).toBeInTheDocument();
  });

  it("does not clear selections when Escape is pressed in the search input", () => {
    render(
      <HistoryView
        history={mockHistory}
        historySearch=""
        onHistorySearchChange={() => {}}
        onApplyRecord={() => {}}
        onCopyRecord={() => {}}
        onDeleteRecord={() => {}}
        onDeleteRecords={() => {}}
        onClearAll={() => {}}
        onImportFile={() => {}}
        onStatusChange={() => {}}
      />
    );
    fireEvent.click(screen.getAllByRole("checkbox")[1]);

    fireEvent.keyDown(screen.getByPlaceholderText("搜索包名、来源或命令..."), { key: "Escape" });

    expect(screen.getByText("复制选中(1)")).toBeInTheDocument();
  });

  it("分页渲染大历史列表并保留跨页选择", () => {
    const largeHistory = Array.from({ length: 205 }, (_, index) => ({
      id: String(index),
      packageName: `pkg${String(index).padStart(3, "0")}`,
      version: "1.0.0",
      toolName: "RLinks",
      command: `install.packages('pkg${index}')`,
      createdAt: String(index),
    }));
    render(
      <HistoryView
        history={largeHistory}
        historySearch=""
        onHistorySearchChange={() => {}}
        onApplyRecord={() => {}}
        onCopyRecord={() => {}}
        onDeleteRecord={() => {}}
        onDeleteRecords={() => {}}
        onClearAll={() => {}}
        onImportFile={() => {}}
        onStatusChange={() => {}}
      />,
    );

    expect(screen.getByText("pkg204")).toBeInTheDocument();
    expect(screen.queryByText("pkg100")).not.toBeInTheDocument();
    fireEvent.click(screen.getByText("下一页", { selector: "button" }));
    expect(screen.getByText("pkg100")).toBeInTheDocument();
    expect(screen.queryByText("pkg204")).not.toBeInTheDocument();
  });
});
