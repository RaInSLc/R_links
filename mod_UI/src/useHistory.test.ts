import { renderHook, act } from '@testing-library/react';
import { useHistory } from './useHistory';
import { vi, describe, it, expect, beforeEach } from 'vitest';
import * as tauriCore from '@tauri-apps/api/core';
import * as clipboard from '@tauri-apps/plugin-clipboard-manager';

vi.mock('@tauri-apps/api/core', () => ({
  invoke: vi.fn(),
}));

vi.mock('@tauri-apps/plugin-clipboard-manager', () => ({
  writeText: vi.fn(),
}));

describe('useHistory Hook', () => {
  beforeEach(() => {
    vi.clearAllMocks();
  });

  it('在成功加载历史记录时应正确设置 history 状态', async () => {
    const mockHistory = [
      {
        id: '1',
        command: 'install.packages("ggplot2")',
        packageName: 'ggplot2',
        version: '3.4.0',
        toolName: 'devtools',
        createdAt: '2026-06-24T12:00:00Z',
      },
    ];

    vi.mocked(tauriCore.invoke).mockImplementation(async (cmd) => {
      if (cmd === 'load_history') return mockHistory;
      return null;
    });

    const setStatus = vi.fn();
    const { result } = renderHook(() => useHistory(setStatus));

    // 等待初始化 load_history 完成
    await act(async () => {
      await new Promise((resolve) => setTimeout(resolve, 10));
    });

    expect(result.current.history).toHaveLength(1);
    expect(result.current.history[0].packageName).toBe('ggplot2');
    expect(setStatus).not.toHaveBeenCalled();
  });

  it('在加载历史记录失败时应设置错误状态信息', async () => {
    vi.mocked(tauriCore.invoke).mockRejectedValue(new Error('磁盘读取失败'));

    const setStatus = vi.fn();
    renderHook(() => useHistory(setStatus));

    await act(async () => {
      await new Promise((resolve) => setTimeout(resolve, 10));
    });

    expect(setStatus).toHaveBeenCalledWith(expect.stringContaining('历史加载失败'));
  });

  it('应能够成功复制历史记录的命令到剪贴板', async () => {
    vi.mocked(tauriCore.invoke).mockResolvedValue([]);
    vi.mocked(clipboard.writeText).mockResolvedValue(undefined);

    const setStatus = vi.fn();
    const { result } = renderHook(() => useHistory(setStatus));

    const record = {
      id: '1',
      command: 'install.packages("ggplot2")',
      packageName: 'ggplot2',
      version: '3.4.0',
      toolName: 'devtools',
      createdAt: '2026-06-24T12:00:00Z',
    };

    await act(async () => {
      await result.current.copyHistoryRecord(record);
    });

    expect(clipboard.writeText).toHaveBeenCalledWith(record.command);
    expect(setStatus).toHaveBeenCalledWith(expect.stringContaining('已复制 ggplot2'));
  });

  it('在删除历史记录时应保存更新后的历史', async () => {
    const mockHistory = [
      {
        id: '1',
        command: 'install.packages("ggplot2")',
        packageName: 'ggplot2',
        version: '3.4.0',
        toolName: 'devtools',
        createdAt: '2026-06-24T12:00:00Z',
      },
    ];

    vi.mocked(tauriCore.invoke).mockImplementation(async (cmd, args) => {
      if (cmd === 'load_history') return mockHistory;
      if (cmd === 'save_history') {
        const next = (args as any).history;
        return next;
      }
      return null;
    });

    const setStatus = vi.fn();
    const { result } = renderHook(() => useHistory(setStatus));

    // 等待初始化
    await act(async () => {
      await new Promise((resolve) => setTimeout(resolve, 10));
    });

    await act(async () => {
      await result.current.deleteHistoryRecord('1');
    });

    expect(tauriCore.invoke).toHaveBeenCalledWith('save_history', { history: [] });
    expect(result.current.history).toHaveLength(0);
    expect(setStatus).toHaveBeenCalledWith('历史记录已删除');
  });

  it('应批量删除多条历史记录且仅落盘一次', async () => {
    const mockHistory = [
      {
        id: '1',
        command: 'install.packages("ggplot2")',
        packageName: 'ggplot2',
        version: '3.4.0',
        toolName: 'devtools',
        createdAt: '2026-06-24T12:00:00Z',
      },
      {
        id: '2',
        command: 'install.packages("dplyr")',
        packageName: 'dplyr',
        version: '1.1.0',
        toolName: 'devtools',
        createdAt: '2026-06-24T13:00:00Z',
      },
      {
        id: '3',
        command: 'install.packages("tidyr")',
        packageName: 'tidyr',
        version: '1.3.0',
        toolName: 'devtools',
        createdAt: '2026-06-24T14:00:00Z',
      },
    ];

    const saveCalls: Array<Array<{ id: string }>> = [];
    vi.mocked(tauriCore.invoke).mockImplementation(async (cmd, args) => {
      if (cmd === 'load_history') return mockHistory;
      if (cmd === 'save_history') {
        const next = (args as any).history;
        saveCalls.push(next);
        return next;
      }
      return null;
    });

    const setStatus = vi.fn();
    const { result } = renderHook(() => useHistory(setStatus));

    // 等待初始化
    await act(async () => {
      await new Promise((resolve) => setTimeout(resolve, 10));
    });

    // 含不存在 id（999），不应影响其余记录
    await act(async () => {
      await result.current.deleteHistoryRecords(['1', '3', '999']);
    });

    // 批量删除只做一次状态过滤 + 单次落盘
    expect(saveCalls).toHaveLength(1);
    expect(saveCalls[0]).toHaveLength(1);
    expect(saveCalls[0][0].id).toBe('2');
    expect(result.current.history).toHaveLength(1);
    // 返回实际删除计数（不存在的 id 不计入）
    expect(setStatus).toHaveBeenCalledWith('已删除 2 条历史记录');
  });

  it('批量删除传入空数组时不应触发保存', async () => {
    vi.mocked(tauriCore.invoke).mockImplementation(async (cmd) => {
      if (cmd === 'load_history') return [];
      return null;
    });

    const setStatus = vi.fn();
    const { result } = renderHook(() => useHistory(setStatus));

    await act(async () => {
      await new Promise((resolve) => setTimeout(resolve, 10));
    });

    await act(async () => {
      await result.current.deleteHistoryRecords([]);
    });

    expect(tauriCore.invoke).not.toHaveBeenCalledWith('save_history', expect.anything());
    expect(setStatus).not.toHaveBeenCalled();
  });

  it('应导入 JSON 历史记录并跳过重复项', async () => {
    const current = [{
      id: '1', command: 'install.packages("ggplot2")', packageName: 'ggplot2',
      version: '3.4.0', toolName: 'RLinks', createdAt: '2026-06-24T12:00:00Z',
    }];
    vi.mocked(tauriCore.invoke).mockImplementation(async (cmd, args) => {
      if (cmd === 'load_history') return current;
      if (cmd === 'save_history') return (args as any).history;
      return null;
    });
    const setStatus = vi.fn();
    const { result } = renderHook(() => useHistory(setStatus));
    await act(async () => { await new Promise((resolve) => setTimeout(resolve, 10)); });
    const file = new File([JSON.stringify([
      current[0],
      { id: '2', command: 'install.packages("dplyr")', packageName: 'dplyr', createdAt: '2026-06-25T12:00:00Z' },
    ])], 'history.json', { type: 'application/json' });

    await act(async () => { await result.current.importHistoryFile(file); });

    expect(tauriCore.invoke).toHaveBeenCalledWith('save_history', {
      history: expect.arrayContaining([expect.objectContaining({ id: '1' }), expect.objectContaining({ id: '2' })]),
    });
    expect(result.current.history).toHaveLength(2);
    expect(setStatus).toHaveBeenCalledWith('已导入 1 条历史记录，跳过 1 条重复记录');
  });

  it('应拒绝无有效命令的历史 JSON', async () => {
    vi.mocked(tauriCore.invoke).mockResolvedValue([]);
    const setStatus = vi.fn();
    const { result } = renderHook(() => useHistory(setStatus));
    const file = new File([JSON.stringify([{ id: '1', packageName: 'dplyr' }])], 'history.json', {
      type: 'application/json',
    });

    await act(async () => { await result.current.importHistoryFile(file); });

    expect(tauriCore.invoke).not.toHaveBeenCalledWith('save_history', expect.anything());
    expect(setStatus).toHaveBeenCalledWith('历史导入失败: 未找到有效命令记录');
  });

  it('应为 ID 冲突但内容不同的导入记录生成新 ID', async () => {
    const current = [{
      id: 'same-id', command: 'install.packages("ggplot2")', packageName: 'ggplot2',
      version: '', toolName: 'base R', createdAt: '1000',
    }];
    vi.mocked(tauriCore.invoke).mockImplementation(async (cmd, args) => {
      if (cmd === 'load_history') return current;
      if (cmd === 'save_history') return (args as any).history;
      return null;
    });
    const setStatus = vi.fn();
    const { result } = renderHook(() => useHistory(setStatus));
    await act(async () => { await new Promise((resolve) => setTimeout(resolve, 10)); });
    const file = new File([JSON.stringify([{
      id: 'same-id', command: 'install.packages("dplyr")', packageName: 'dplyr',
      version: '', toolName: 'base R', createdAt: '2000',
    }])], 'history.json', { type: 'application/json' });

    await act(async () => { await result.current.importHistoryFile(file); });

    expect(result.current.history).toHaveLength(2);
    expect(result.current.history[0].id).toMatch(/^import-/);
    expect(result.current.history[0].id).not.toBe('same-id');
    expect(setStatus).toHaveBeenCalledWith('已导入 1 条历史记录');
  });
});
