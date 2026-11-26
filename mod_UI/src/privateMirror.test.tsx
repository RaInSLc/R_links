import { render, renderHook, screen, fireEvent, waitFor } from '@testing-library/react';
import { vi, describe, it, expect, beforeEach } from 'vitest';
import '@testing-library/jest-dom';
import * as tauriCore from '@tauri-apps/api/core';

import { SettingsNetworkPanel } from './SettingsNetworkPanel';
import { useScriptGeneration } from './useScriptGeneration';
import { sanitizeImportedSettings } from './settingsSanitize';
import { settingsFromPublicSettings } from './useSettings';
import { methodSupportsInput, sanitizePublicSettings } from './utils';
import {
  DEFAULT_PRIVATE_MIRROR, defaultSettings, methods,
  type Settings,
} from './types';

vi.mock('@tauri-apps/api/core', () => ({ invoke: vi.fn(async () => '等待输入...') }));

describe('私有镜像安装策略', () => {
  it('在安装策略列表中提供私有镜像选项', () => {
    const item = methods.find((method) => method.id === 'privateMirror');
    expect(item).toBeDefined();
    expect(item?.title).toBe('私有镜像');
    expect(item?.description).toContain('私有镜像');
  });

  it('默认地址使用 HTTP 私有镜像基地址', () => {
    expect(defaultSettings.privateMirror).toBe(DEFAULT_PRIVATE_MIRROR);
    expect(DEFAULT_PRIVATE_MIRROR.startsWith('http://')).toBe(true);
  });

  it('私有镜像与智能路由一样不限制输入形态', () => {
    const profile = { total: 2, archiveUrls: 1, repositories: 1 };
    expect(methodSupportsInput('privateMirror', profile)).toBe(true);
    expect(methodSupportsInput('privateMirror', profile)).toBe(methodSupportsInput('auto', profile));
    // 明确安装方式仍受输入形态约束，不能因为新增策略而放宽。
    expect(methodSupportsInput('github', profile)).toBe(false);
  });

  it('后端下发的设置缺少私有镜像字段时回退默认地址', () => {
    const sanitized = sanitizePublicSettings({ proxy: '', cranMirror: 'https://cloud.r-project.org' });
    expect(sanitized.privateMirror).toBe(DEFAULT_PRIVATE_MIRROR);
    const kept = sanitizePublicSettings({ privateMirror: 'http://mirror.local/rt' });
    expect(kept.privateMirror).toBe('http://mirror.local/rt');
  });

  it('导入设置时补齐私有镜像字段', () => {
    const current: Settings = { ...defaultSettings, privateMirror: 'http://old.local/rt' };
    expect(sanitizeImportedSettings({}, current).privateMirror).toBe('http://old.local/rt');
    expect(sanitizeImportedSettings({ privateMirror: 'http://new.local/rt' }, current).privateMirror)
      .toBe('http://new.local/rt');
    expect(sanitizeImportedSettings({ privateMirror: 42 }, current).privateMirror)
      .toBe('http://old.local/rt');
  });

  it('PublicSettings 映射保留私有镜像地址', () => {
    const mapped = settingsFromPublicSettings(
      sanitizePublicSettings({ privateMirror: 'http://mirror.local/rt' }),
    );
    expect(mapped.privateMirror).toBe('http://mirror.local/rt');
  });

  it('生成脚本时把私有镜像地址传给后端', async () => {
    const invoke = vi.mocked(tauriCore.invoke);
    invoke.mockClear();
    const settings: Settings = { ...defaultSettings, privateMirror: 'http://mirror.local/rt' };
    renderHook(() => useScriptGeneration(
      'dplyr', 'r', defaultSettings.pipIndex, defaultSettings.condaChannels, 'privateMirror',
      true, true, true, false, false, settings, '', [], false, vi.fn(),
    ));

    await waitFor(() => expect(invoke).toHaveBeenCalledWith(
      'generate_script',
      expect.objectContaining({
        options: expect.objectContaining({
          method: 'privateMirror',
          privateMirror: 'http://mirror.local/rt',
        }),
      }),
    ));
  });

  it('设置页可以编辑并回传私有镜像地址', () => {
    const onPrivateMirrorChange = vi.fn();
    render(<SettingsNetworkPanel
      settings={{ ...defaultSettings }}
      tokenConfigured={false}
      showToken={false}
      settingsBusy={false}
      speedTesting={false}
      speedResults={[]}
      networkDiagnostics={[]}
      diagnosticsBusy={false}
      onProxyChange={vi.fn()}
      onTokenChange={vi.fn()}
      onTokenToggle={vi.fn()}
      onClearToken={vi.fn()}
      onFullSearchChange={vi.fn()}
      onSearchConcurrencyChange={vi.fn()}
      onCranMirrorChange={vi.fn()}
      onPrivateMirrorChange={onPrivateMirrorChange}
      onRLibPathChange={vi.fn()}
      onMirrorSelect={vi.fn()}
      onSaveSettings={vi.fn()}
      onTestSpeed={vi.fn()}
      onTestNetwork={vi.fn()}
    />);

    const input = screen.getByDisplayValue(DEFAULT_PRIVATE_MIRROR);
    expect(input).toBeInTheDocument();
    expect(screen.getByText('私有镜像地址')).toBeInTheDocument();
    fireEvent.change(input, { target: { value: 'http://mirror.local/rt' } });
    expect(onPrivateMirrorChange).toHaveBeenCalledWith('http://mirror.local/rt');
  });
});

beforeEach(() => {
  vi.mocked(tauriCore.invoke).mockClear();
});
