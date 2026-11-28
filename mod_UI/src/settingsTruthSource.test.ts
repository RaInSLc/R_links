import { renderHook, act, waitFor } from '@testing-library/react';
import { vi, describe, it, expect, beforeEach } from 'vitest';
import * as tauriCore from '@tauri-apps/api/core';

import { useScriptGeneration } from './useScriptGeneration';
import { sanitizeImportedSettings } from './settingsSanitize';
import { sanitizePublicSettings } from './utils-sanitize';
import { useSettings, settingsFromPublicSettings } from './useSettings';
import { defaultSettings } from './types';

vi.mock('@tauri-apps/api/core', () => ({ invoke: vi.fn() }));

/**
 * P1 真值源统一锁定：conditional/installDependencies/showRemoteVersion/verifyInstall/
 * parallelInstall 五个开关以 settings 为单一真值源。
 * 核心收益是"恢复默认"（replaceSettingsFromUser 整份替换 settings）能同步覆盖这五个开关；
 * 本文件用纯函数断言 + generate_script 参数断言把该契约固定下来。
 */
describe('五个策略开关的 settings 单一真值源', () => {
  beforeEach(() => {
    vi.mocked(tauriCore.invoke).mockClear();
  });

  it('PublicSettings 缺 verifyInstall/parallelInstall 字段时回落 false（旧后端兼容）', () => {
    const sanitized = sanitizePublicSettings({ proxy: '', cranMirror: 'https://cloud.r-project.org' });
    expect(sanitized.verifyInstall).toBe(false);
    expect(sanitized.parallelInstall).toBe(false);
  });

  it('PublicSettings 携带 verifyInstall/parallelInstall 时透传', () => {
    const sanitized = sanitizePublicSettings({ verifyInstall: true, parallelInstall: true });
    expect(sanitized.verifyInstall).toBe(true);
    expect(sanitized.parallelInstall).toBe(true);
  });

  it('settingsFromPublicSettings 透传 verifyInstall/parallelInstall 到 Settings', () => {
    const mapped = settingsFromPublicSettings(
      sanitizePublicSettings({ verifyInstall: true, parallelInstall: true }),
    );
    expect(mapped.verifyInstall).toBe(true);
    expect(mapped.parallelInstall).toBe(true);
  });

  it('导入设置时 verifyInstall/parallelInstall 保留当前值或接受合法新值', () => {
    const current = { ...defaultSettings, verifyInstall: true, parallelInstall: true };
    expect(sanitizeImportedSettings({}, current).verifyInstall).toBe(true);
    expect(sanitizeImportedSettings({}, current).parallelInstall).toBe(true);
    expect(sanitizeImportedSettings({ verifyInstall: false }, current).verifyInstall).toBe(false);
    expect(sanitizeImportedSettings({ parallelInstall: false }, current).parallelInstall).toBe(false);
    // 非布尔值不覆盖当前值。
    expect(sanitizeImportedSettings({ verifyInstall: 42 }, current).verifyInstall).toBe(true);
  });

  it('默认值与 GenerateOptions 默认一致：verifyInstall/parallelInstall 为 false', () => {
    expect(defaultSettings.verifyInstall).toBe(false);
    expect(defaultSettings.parallelInstall).toBe(false);
    expect(defaultSettings.conditional).toBe(true);
    expect(defaultSettings.installDependencies).toBe(true);
    expect(defaultSettings.showRemoteVersion).toBe(true);
  });

  it('恢复默认后五个开关回到默认值（replaceSettingsFromUser 整份替换即覆盖开关）', async () => {
    vi.mocked(tauriCore.invoke).mockImplementation(async (cmd) => {
      if (cmd === 'load_settings') return { ...defaultSettings };
      if (cmd === 'save_settings') return { ...defaultSettings };
      return null;
    });
    const setStatus = vi.fn();
    const { result } = renderHook(() => useSettings(setStatus));
    await act(async () => {
      await new Promise((resolve) => setTimeout(resolve, 0));
    });
    // 先把五个开关漂移到非默认值（模拟旧双真值源时代 localStorage 与 settings 的分叉）。
    act(() => {
      result.current.updateSettingsFromUser((current) => ({
        ...current,
        conditional: false, installDependencies: false, showRemoteVersion: false,
        verifyInstall: true, parallelInstall: true,
      }));
    });
    expect([result.current.settings.conditional, result.current.settings.installDependencies,
      result.current.settings.showRemoteVersion, result.current.settings.verifyInstall,
      result.current.settings.parallelInstall])
      .toEqual([false, false, false, true, true]);
    // "恢复默认"走 replaceSettingsFromUser（整份替换 settings），修复后必须同步覆盖五个开关。
    act(() => {
      result.current.replaceSettingsFromUser({ ...defaultSettings });
    });
    expect([result.current.settings.conditional, result.current.settings.installDependencies,
      result.current.settings.showRemoteVersion, result.current.settings.verifyInstall,
      result.current.settings.parallelInstall])
      .toEqual([true, true, true, false, false]);
  });

  it('脚本生成从 settings 读取 verifyInstall 并映射为 appendVerify 传给后端', async () => {
    vi.mocked(tauriCore.invoke).mockResolvedValue('脚本');
    const settings = { ...defaultSettings, verifyInstall: true, parallelInstall: true };
    renderHook(() => useScriptGeneration(
      'dplyr', 'r', settings.pipIndex, settings.condaChannels, 'auto',
      settings, '', [], false, vi.fn(),
    ));
    await waitFor(() => expect(tauriCore.invoke).toHaveBeenCalledWith(
      'generate_script',
      expect.objectContaining({
        options: expect.objectContaining({
          appendVerify: true,
          parallelInstall: true,
        }),
        showRemoteVersion: true,
      }),
    ));
  });

  it('settings 关闭 verifyInstall 时 appendVerify 为 false', async () => {
    vi.mocked(tauriCore.invoke).mockResolvedValue('脚本');
    const settings = { ...defaultSettings, verifyInstall: false };
    renderHook(() => useScriptGeneration(
      'dplyr', 'r', settings.pipIndex, settings.condaChannels, 'auto',
      settings, '', [], false, vi.fn(),
    ));
    await waitFor(() => expect(tauriCore.invoke).toHaveBeenCalledWith(
      'generate_script',
      expect.objectContaining({
        options: expect.objectContaining({ appendVerify: false }),
      }),
    ));
  });
});
