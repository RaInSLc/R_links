import type { SearchResult } from "./utils";

/**
 * 私有镜像默认基地址；与 Rust 侧 `DEFAULT_PRIVATE_MIRROR_BASE` 保持一致。
 * 私有镜像是内网自建服务，使用 HTTP + 显式端口，不能套用 CRAN 镜像的强制 HTTPS 规则。
 */
export const DEFAULT_PRIVATE_MIRROR = "http://iyun70.com:18011/softs/Rpackages";

export type View = "workspace" | "report" | "history" | "settings";
export type Ecosystem = "r" | "r-binary" | "pip" | "conda";
export type Method =
  | "auto"
  | "privateMirror"
  | "devtools"
  | "remotes"
  | "github"
  | "base"
  | "version"
  | "biocManager"
  | "checkSystem";

export interface Settings {
  proxy: string;
  githubToken: string;
  cranMirror: string;
  /** 私有镜像基地址；仅「私有镜像」安装策略使用，允许 HTTP。 */
  privateMirror: string;
  rLibPath: string;
  fullSearch: boolean;
  searchConcurrency: number;
  archiveGithubMajorGap: number;
  conditional: boolean;
  installDependencies: boolean;
  showRemoteVersion: boolean;
  /** 安装后验证（映射 GenerateOptions.appendVerify）；settings 单一真值源。 */
  verifyInstall: boolean;
  /** 并行安装；settings 单一真值源。 */
  parallelInstall: boolean;
  useCache: boolean;
  maxCacheEntries: number;
  useFilter: boolean;
  resolveDependencies: boolean;
  maxDependencyDepth: number;
  includeLightDependencies: boolean;
  maxDependencyNodes: number;
  pinnedMethods: Method[];
  pipIndex: string;
  condaChannels: string[];
  aiEnabled: boolean;
  aiEndpoint: string;
  aiModel: string;
  aiApiKey: string;
}

export interface InputRules {
  separators: string[];
  stripQuotes: boolean;
  stripCParens: boolean;
  commentChars: string[];
  splitSpaces: boolean;
  excludeRegex: string[];
  excludeKeywords: string[];
}

export interface InputProfile {
  total: number;
  archiveUrls: number;
  repositories: number;
}

export interface SearchLogBatchEvent {
  runId: number;
  messages: string[];
}

export interface SearchProgressEvent {
  runId: number;
  result: SearchResult;
}

export const defaultSettings: Settings = {
  proxy: "",
  githubToken: "",
  cranMirror: "https://cloud.r-project.org",
  privateMirror: DEFAULT_PRIVATE_MIRROR,
  rLibPath: "",
  fullSearch: false,
  searchConcurrency: 6,
  archiveGithubMajorGap: 1,
  conditional: true,
  installDependencies: true,
  showRemoteVersion: true,
  verifyInstall: false,
  parallelInstall: false,
  useCache: true,
  maxCacheEntries: 1000,
  useFilter: true,
  resolveDependencies: true,
  maxDependencyDepth: 2,
  includeLightDependencies: false,
  maxDependencyNodes: 100,
  pinnedMethods: ["auto", "base", "biocManager", "github"],
  pipIndex: "https://pypi.org",
  condaChannels: ["conda-forge", "bioconda"],
  aiEnabled: false,
  aiEndpoint: "http://127.0.0.1:7864/v1",
  aiModel: "hy3",
  aiApiKey: "",
};

export const defaultInputRules: InputRules = {
  separators: [",", ";"],
  stripQuotes: true,
  stripCParens: true,
  commentChars: ["#"],
  splitSpaces: false,
  excludeRegex: [],
  excludeKeywords: [],
};

export const defaultPinnedMethods: Method[] = [...defaultSettings.pinnedMethods];

export const methods: Array<{
  id: Method;
  title: string;
  description: string;
  /** 展示层默认隐藏标记：hidden 项不出现在策略抽屉方法卡片与 pin chips 中（默认隐藏≠删除，Method 联合类型与后端白名单均保留）。 */
  hidden?: boolean;
}> = [
  { id: "auto", title: "智能路由", description: "根据检索结果自动选择来源" },
  { id: "privateMirror", title: "私有镜像", description: "CRAN/Bioc/GitHub 统一走私有镜像" },
  { id: "base", title: "CRAN", description: "install.packages" },
  { id: "biocManager", title: "Bioconductor", description: "BiocManager::install" },
  { id: "github", title: "GitHub", description: "remotes::install_github" },
  { id: "remotes", title: "远程地址", description: "remotes::install_url" },
  // devtools/version 与 remotes::install_url（远程地址）+ 同步远程版本开关语义重叠，默认隐藏。
  { id: "devtools", title: "devtools", description: "devtools::install_url", hidden: true },
  { id: "version", title: "版本查询", description: "packageVersion", hidden: true },
  { id: "checkSystem", title: "包加载检测", description: "批量检测安装与加载报错" },
];

/** 策略抽屉默认展示的方法（不含 hidden 标记项）；method 9 → 7 可见。 */
export const visibleMethods = methods.filter((method) => !method.hidden);

export const mirrors = [
  { label: "Posit Cloud", value: "https://cloud.r-project.org" },
  { label: "Posit Package Manager", value: "https://packagemanager.posit.co/cran/latest" },
  { label: "清华大学", value: "https://mirrors.tuna.tsinghua.edu.cn/CRAN/" },
  { label: "中国科学技术大学", value: "https://mirrors.ustc.edu.cn/CRAN/" },
  { label: "北京外国语大学", value: "https://mirrors.bfsu.edu.cn/CRAN/" },
];

export const sourceNames: Record<string, string> = {
  cran: "CRAN",
  "cran-binary": "R 二进制镜像",
  bioc: "Bioconductor",
  biocGit: "Bioc 历史版",
  github: "GitHub",
  "r-forge": "R-Forge",
  none: "未找到",
  pip: "Pip",
  conda: "Conda",
};

/** 应用更新的状态机；界面（侧边栏版本徽标、设置页）与更新流程共用同一份定义。 */
export type UpdateState =
  | "idle"
  | "checking"
  | "available"
  | "downloading"
  | "installing"
  | "readyToRestart"
  | "upToDate"
  | "error";

/** 更新失败的阶段：用于把「跑不通」拆成可执行的结论，而不是一句笼统的失败。 */
export type UpdateFailureStage =
  | "manifest-missing"
  | "signature"
  | "permission"
  | "network"
  | "unknown";

/** 由后端 `inspect_updater_config` 读取的、真正生效的更新配置。 */
export interface UpdaterConfigInfo {
  endpoints: string[];
  pubkeyKeyId: string | null;
  currentVersion: string;
}
