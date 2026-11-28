import { render, screen, fireEvent, waitFor, within } from '@testing-library/react';
import App from './App';
import { vi, describe, it, expect, beforeEach } from 'vitest';
import * as tauriCore from '@tauri-apps/api/core';
import { writeText } from '@tauri-apps/plugin-clipboard-manager';
import { check } from '@tauri-apps/plugin-updater';
import '@testing-library/jest-dom';

vi.mock('@tauri-apps/api/core', () => ({
  invoke: vi.fn(),
}));

vi.mock('@tauri-apps/plugin-clipboard-manager', () => ({
  writeText: vi.fn(),
}));

vi.mock('@tauri-apps/plugin-updater', () => ({
  check: vi.fn(),
}));

describe('App Component Input Validation', () => {
  beforeEach(() => {
    vi.clearAllMocks();
    localStorage.clear();
    vi.stubGlobal('navigator', {
      ...navigator,
      clipboard: {
        writeText: vi.fn().mockResolvedValue(undefined),
      },
    });
    vi.mocked(tauriCore.invoke).mockImplementation(async (cmd, args) => {
      if (cmd === 'load_history') return [];
      if (cmd === 'load_input_rules') return { separators: [','], commentChars: ['#'], stripQuotes: true, stripCParens: true, splitSpaces: false };
      if (cmd === 'load_settings') return { proxy: '', githubToken: '', cranMirror: '', fullSearch: false, searchConcurrency: 6, archiveGithubMajorGap: 1, conditional: true, installDependencies: true, showRemoteVersion: true, useCache: true, maxCacheEntries: 1000, useFilter: true, resolveDependencies: true, maxDependencyDepth: 2, includeLightDependencies: false, maxDependencyNodes: 100, pinnedMethods: ['auto', 'base', 'biocManager', 'github'] };
      // 策略开关真值源统一后，切换开关会立即走 save_settings 持久化；
      // 回显保存快照，模拟真实后端"保存成功即返回生效设置"的行为。
      if (cmd === 'save_settings') return { ...((args as Record<string, unknown> | undefined)?.settings as Record<string, unknown> | undefined ?? {}) };
      if (cmd === 'generate_script') return 'install.packages("ggplot2")';
      if (cmd === 'inspect_updater_config') {
        return {
          endpoints: ['https://github.com/RaInSLc/R_links/releases/latest/download/latest.json'],
          pubkeyKeyId: '4D8250359656C71F',
          currentVersion: '0.2.5',
        };
      }
      return null;
    });
  });

  it('如果输入包含非法控制字符，应当拒绝并显示状态提示', async () => {
    render(<App />);

    const textarea = screen.getByLabelText('R 包输入列表');
    expect(textarea).toBeInTheDocument();

    fireEvent.change(textarea, { target: { value: 'ggplot2\u0000' } });

    await waitFor(() => {
      const statusChip = screen.getByRole('status');
      expect(statusChip).toHaveTextContent(/超出限制或包含非法字符/);
    });
    expect(textarea).toHaveValue('');
  });

  it('修改输入后立即复制不得复制上一轮脚本', async () => {
    render(<App />);
    const textarea = screen.getByLabelText('R 包输入列表');
    fireEvent.change(textarea, { target: { value: 'ggplot2' } });
    await waitFor(() => expect(screen.getByLabelText('生成的 R 脚本')).toHaveTextContent('install.packages'));
    vi.mocked(writeText).mockClear();
    fireEvent.change(textarea, { target: { value: 'dplyr' } });
    fireEvent.click(screen.getByRole('button', { name: /复制脚本/ }));
    expect(writeText).not.toHaveBeenCalled();
  });

  it('新输入生成失败后清除旧脚本', async () => {
    render(<App />);
    const textarea = screen.getByLabelText('R 包输入列表');
    fireEvent.change(textarea, { target: { value: 'ggplot2' } });
    await waitFor(() => expect(screen.getByLabelText('生成的 R 脚本')).toHaveTextContent('install.packages'));
    vi.mocked(tauriCore.invoke).mockImplementation(async (command) => { if (command === 'generate_script') throw new Error('测试生成失败'); return null; });
    fireEvent.change(textarea, { target: { value: 'dplyr' } });
    await waitFor(() => expect(screen.getByRole('status')).toHaveTextContent('生成失败'));
    expect(screen.getByLabelText('生成的 R 脚本')).toBeEmptyDOMElement();
  });

  it('如果单行字节超出限制，应当拒绝输入', async () => {
    render(<App />);

    const textarea = screen.getByLabelText('R 包输入列表');
    
    const longLine = 'a'.repeat(2049);
    fireEvent.change(textarea, { target: { value: longLine } });

    await waitFor(() => {
      const statusChip = screen.getByRole('status');
      expect(statusChip).toHaveTextContent(/超出限制或包含非法字符/);
    });
    expect(textarea).toHaveValue('');
  });

  it('手动输入时应保留换行，允许连续输入多行包名', async () => {
    render(<App />);

    const textarea = screen.getByLabelText('R 包输入列表');
    fireEvent.change(textarea, { target: { value: 'scTenifoldKnk_1.0.3.tar.gz\n' } });
    fireEvent.change(textarea, {
      target: {
        value: 'http://192.168.5.250:8011/softs/Rpackages/scTenifoldKnk_1.0.3.tar.gz\nscTenifoldNet',
      },
    });

    await waitFor(() => {
      expect(textarea).toHaveValue(
        'http://192.168.5.250:8011/softs/Rpackages/scTenifoldKnk_1.0.3.tar.gz\nscTenifoldNet',
      );
    });
  });

  it('报告页复制安装指令失败时，应当显示状态提示', async () => {
    localStorage.setItem('rlinks_input', 'ggplot2');
    vi.mocked(tauriCore.invoke).mockImplementation(async (cmd) => {
      if (cmd === 'load_history') return [];
      if (cmd === 'load_input_rules') return { separators: [','], commentChars: ['#'], stripQuotes: true, stripCParens: true, splitSpaces: false };
      if (cmd === 'load_settings') return { proxy: '', githubToken: '', cranMirror: '', fullSearch: false, searchConcurrency: 6, archiveGithubMajorGap: 1, conditional: true, installDependencies: true, showRemoteVersion: true, useCache: true, maxCacheEntries: 1000, useFilter: true, resolveDependencies: true, maxDependencyDepth: 2, includeLightDependencies: false, maxDependencyNodes: 100, pinnedMethods: ['auto', 'base', 'biocManager', 'github'] };
      if (cmd === 'load_cached_results') return [{ package: 'ggplot2', requestedVersion: '', latestVersion: '3.5.0', repository: '', realName: 'ggplot2', source: 'cran', found: true, message: '缓存命中', status: 'found' }];
      if (cmd === 'generate_result_commands') return ['install.packages("ggplot2")'];
      if (cmd === 'generate_script') return 'install.packages("ggplot2")';
      return null;
    });
    vi.mocked(writeText).mockRejectedValueOnce(new Error('clipboard denied'));

    render(<App />);
    fireEvent.click(screen.getByText('检索报告'));

    const copyButton = await screen.findByTitle(/复制安装指令: install/);
    fireEvent.click(copyButton);

    await waitFor(() => {
      expect(screen.getByRole('status')).toHaveTextContent('复制安装指令失败: clipboard denied');
    });
  });

  it('点击「保存设置」时应发出可 JSON 序列化的保存负载', async () => {
    const publicSettings = {
      proxy: '', githubTokenConfigured: false, cranMirror: 'https://cloud.r-project.org', rLibPath: '',
      fullSearch: false, searchConcurrency: 6, archiveGithubMajorGap: 1, conditional: true,
      installDependencies: true, showRemoteVersion: true, useCache: true, maxCacheEntries: 1000,
      useFilter: true, resolveDependencies: true, maxDependencyDepth: 2, includeLightDependencies: false,
      maxDependencyNodes: 100, pinnedMethods: ['auto', 'base', 'biocManager', 'github'],
      pipIndex: 'https://pypi.org', condaChannels: ['conda-forge'],
    };
    const invoke = vi.mocked(tauriCore.invoke);
    invoke.mockImplementation(async (cmd) => {
      if (cmd === 'load_history') return [];
      if (cmd === 'load_input_rules') return { separators: [','], commentChars: ['#'], stripQuotes: true, stripCParens: true, splitSpaces: false, excludeRegex: [], excludeKeywords: [] };
      if (cmd === 'load_settings' || cmd === 'save_settings') return { ...publicSettings };
      if (cmd === 'generate_script') return 'install.packages("ggplot2")';
      return null;
    });

    render(<App />);
    fireEvent.click(screen.getByText('网络设置'));
    fireEvent.click(screen.getByText('保存设置'));

    await waitFor(() => {
      const call = invoke.mock.calls.find(([cmd]) => cmd === 'save_settings');
      expect(call).toBeDefined();
      // 回归：若 onClick 直接绑定 persistSettings，React 会把合成事件当作 overrides 传入；
      // 展开事件对象后序列化会因循环引用抛错，保存永远无法成功。
      expect(() => JSON.stringify(call?.[1])).not.toThrow();
      const payload = call?.[1] as { settings: Record<string, unknown> } | undefined;
      expect(typeof payload?.settings?.cranMirror).toBe('string');
      expect(typeof payload?.settings?.searchConcurrency).toBe('number');
    });
    await waitFor(() => {
      expect(screen.getByRole('status')).toHaveTextContent('设置已保存并立即生效');
    });
  });

  it('点击「保存过滤规则」时应发出完整的 InputRules 而非事件对象', async () => {
    const invoke = vi.mocked(tauriCore.invoke);
    invoke.mockImplementation(async (cmd) => {
      if (cmd === 'load_history') return [];
      if (cmd === 'load_input_rules') return { separators: [','], commentChars: ['#'], stripQuotes: true, stripCParens: true, splitSpaces: false, excludeRegex: [], excludeKeywords: [] };
      if (cmd === 'save_input_rules') return null;
      if (cmd === 'generate_script') return 'install.packages("ggplot2")';
      return null;
    });

    render(<App />);
    fireEvent.click(screen.getByText('网络设置'));
    fireEvent.click(screen.getByText('输入过滤'));
    fireEvent.click(screen.getByText('保存过滤规则'));

    await waitFor(() => {
      const call = invoke.mock.calls.find(([cmd]) => cmd === 'save_input_rules');
      expect(call).toBeDefined();
      // 回归：直接把 onSaveInputRules 交给 onClick 会把 MouseEvent 当作 rules 发给后端，
      // 后端因缺少必需字段反序列化失败，且形参默认值 inputRules 永不生效。
      const { rules } = call?.[1] as { rules: Record<string, unknown> };
      expect(Array.isArray(rules.separators)).toBe(true);
      expect(Array.isArray(rules.commentChars)).toBe(true);
      expect(Array.isArray(rules.excludeRegex)).toBe(true);
      expect(Array.isArray(rules.excludeKeywords)).toBe(true);
      expect(typeof rules.stripQuotes).toBe('boolean');
    });
    await waitFor(() => {
      expect(screen.getByRole('status')).toHaveTextContent('过滤规则已保存并立即生效');
    });
  });

  it('更新清单缺失时应显示明确提示', async () => {
    vi.mocked(check).mockRejectedValueOnce(new Error('Could not fetch a valid release JSON from the remote'));
    render(<App />);

    fireEvent.click(screen.getByText('网络设置'));
    fireEvent.click(screen.getByText('界面与系统'));
    fireEvent.click(screen.getByText('检查更新'));

    await waitFor(() => {
      expect(screen.getByText(/缺少 latest\.json 自动更新清单/)).toBeInTheDocument();
    });
  });

  it('更新清单网络请求失败时应显示代理与手动更新提示', async () => {
    vi.mocked(check).mockRejectedValueOnce(new Error('error sending request for url (https://github.com/RaInSLc/R_links/releases/latest/download/latest.json)'));
    render(<App />);

    fireEvent.click(screen.getByText('网络设置'));
    fireEvent.click(screen.getByText('界面与系统'));
    fireEvent.click(screen.getByText('检查更新'));

    await waitFor(() => {
      expect(screen.getByText(/无法连接更新源/)).toBeInTheDocument();
      expect(screen.getByText(/配置代理后重试/)).toBeInTheDocument();
      // 失败文案必须带上真正生效的更新端点，否则无法定位是哪一层断了。
      expect(
        screen.getAllByText(/releases\/latest\/download\/latest\.json/).length,
      ).toBeGreaterThan(1);
    });
  });

  it('检查更新时应复用网络代理设置', async () => {
    vi.mocked(tauriCore.invoke).mockImplementation(async (cmd) => {
      if (cmd === 'load_history') return [];
      if (cmd === 'load_input_rules') return { separators: [','], commentChars: ['#'], stripQuotes: true, stripCParens: true, splitSpaces: false };
      if (cmd === 'load_settings') return { proxy: 'http://127.0.0.1:7890', githubToken: '', cranMirror: '', fullSearch: false, searchConcurrency: 6, archiveGithubMajorGap: 1, conditional: true, installDependencies: true, showRemoteVersion: true, useCache: true, maxCacheEntries: 1000, useFilter: true, resolveDependencies: true, maxDependencyDepth: 2, includeLightDependencies: false, maxDependencyNodes: 100, pinnedMethods: ['auto', 'base', 'biocManager', 'github'] };
      if (cmd === 'generate_script') return 'install.packages("ggplot2")';
      return null;
    });
    vi.mocked(check).mockResolvedValueOnce(null);
    render(<App />);

    fireEvent.click(screen.getByText('网络设置'));
    await waitFor(() => {
      expect(screen.getByDisplayValue('http://127.0.0.1:7890')).toBeInTheDocument();
    });
    fireEvent.click(screen.getByText('界面与系统'));
    fireEvent.click(screen.getByText('检查更新'));

    await waitFor(() => {
      expect(check).toHaveBeenCalledWith(expect.objectContaining({
        proxy: 'http://127.0.0.1:7890',
        timeout: 30000,
      }));
    });
  });

  it('切换安装后验证时，应当重新生成带验证选项的脚本', async () => {
    render(<App />);

    fireEvent.change(screen.getByLabelText('R 包输入列表'), { target: { value: 'ggplot2' } });

    await waitFor(() => {
      expect(vi.mocked(tauriCore.invoke)).toHaveBeenCalledWith(
        'generate_script',
        expect.objectContaining({
          options: expect.objectContaining({ appendVerify: false, archiveGithubMajorGap: 1 }),
        }),
      );
    });

    fireEvent.click(screen.getByText('配置策略'));
    fireEvent.click(await screen.findByText('安装后验证'));

    await waitFor(() => {
      expect(vi.mocked(tauriCore.invoke)).toHaveBeenCalledWith(
        'generate_script',
        expect.objectContaining({
          options: expect.objectContaining({ appendVerify: true }),
        }),
      );
    });
  });

  it('安装策略对话框应管理焦点并在关闭后恢复触发按钮', async () => {
    render(<App />);
    const trigger = screen.getByText('配置策略');

    fireEvent.click(trigger);
    const dialog = await screen.findByRole('dialog', { name: '安装策略配置' });
    const buttons = within(dialog).getAllByRole('button');
    await waitFor(() => expect(buttons[0]).toHaveFocus());

    buttons[buttons.length - 1].focus();
    fireEvent.keyDown(buttons[buttons.length - 1], { key: 'Tab' });
    expect(buttons[0]).toHaveFocus();
    fireEvent.keyDown(window, { key: 'Escape' });

    await waitFor(() => expect(screen.queryByRole('dialog', { name: '安装策略配置' })).not.toBeInTheDocument());
    await waitFor(() => expect(trigger).toHaveFocus());
  });

  it('点击混合文本建议时，应当提取规范输入', async () => {
    render(<App />);

    const textarea = screen.getByLabelText('R 包输入列表');
    fireEvent.change(textarea, { target: { value: 'install.packages(c("dplyr", "ggplot2"))\nlibrary(Seurat)' } });

    fireEvent.click(await screen.findByText('提取规范输入'));

    await waitFor(() => {
      expect(textarea).toHaveValue('dplyr\nggplot2\nSeurat');
      expect(screen.getByRole('status')).toHaveTextContent('已应用智能建议：检测到混合文本');
    });
  });

  it('修改常用策略时应保存到后端设置', async () => {
    render(<App />);

    fireEvent.click(screen.getByText('配置策略'));
    const remoteButtons = screen.getAllByText('远程地址');
    fireEvent.click(remoteButtons[remoteButtons.length - 1]);

    await waitFor(() => {
      expect(tauriCore.invoke).toHaveBeenCalledWith('save_settings', expect.objectContaining({
        settings: expect.objectContaining({
          pinnedMethods: expect.arrayContaining(['remotes']),
        }),
      }));
    });
  });

  it('设置页策略开关应保存完整最新设置快照', async () => {
    render(<App />);

    // 策略开关 UI 已收敛：设置页不再有「条件安装」开关，统一在工作台「配置策略」抽屉中切换。
    fireEvent.click(screen.getByText('配置策略'));
    const drawer = await screen.findByRole('dialog', { name: '安装策略配置' });
    fireEvent.click(within(drawer).getByText('条件安装'));

    await waitFor(() => {
      expect(tauriCore.invoke).toHaveBeenCalledWith('save_settings', expect.objectContaining({
        settings: expect.objectContaining({
          conditional: false,
          installDependencies: true,
          showRemoteVersion: true,
          useCache: true,
          maxCacheEntries: 1000,
        }),
      }));
    });
  });

  it('手动输入 Markdown 表格行不应被改写', async () => {
    render(<App />);

    const textarea = screen.getByLabelText('R 包输入列表');
    fireEvent.change(textarea, { target: { value: '| dplyr | CRAN |' } });

    await waitFor(() => expect(textarea).toHaveValue('| dplyr | CRAN |'));
  });

  it('手动输入应保留尾随空行', async () => {
    render(<App />);

    const textarea = screen.getByLabelText('R 包输入列表');
    fireEvent.change(textarea, { target: { value: 'dplyr\n\n' } });

    await waitFor(() => expect(textarea).toHaveValue('dplyr\n\n'));
  });
});
