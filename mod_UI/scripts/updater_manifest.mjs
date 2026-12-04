import fs from "node:fs";
import { createHash, createPublicKey, verify } from "node:crypto";
import path from "node:path";
import { fileURLToPath } from "node:url";

export const projectRoot = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");

const BASE64_ALPHABET = /^[A-Za-z0-9+/]+={0,2}$/;

function decodeBase64Strict(value, label) {
  const trimmed = value.trim();
  if (!BASE64_ALPHABET.test(trimmed) || trimmed.length % 4 !== 0) {
    throw new Error(`${label} 不是合法的 base64（长度 ${trimmed.length}）`);
  }
  return Buffer.from(trimmed, "base64");
}

/**
 * 取出 minisign 公钥/签名里的密钥 ID，解码链路与
 * `tauri-plugin-updater::verify_signature` 完全一致：
 * 外层 base64 解出文本 → 第二行再 base64 解出二进制 → `[2..10]` 为 key id。
 *
 * 算法标识两者都要接受：`Ed` 为普通签名，`ED` 为预哈希签名——Tauri 的
 * `tauri signer sign` 输出的正是 `ED`，只认 `Ed` 会把合法签名判为非法。
 */
export function minisignKeyId(encoded, label = "minisign 数据") {
  const text = decodeBase64Strict(encoded, label).toString("utf8");
  const body = text
    .split(/\r?\n/)
    .map((line) => line.trim())
    .filter((line) => line && !line.startsWith("untrusted comment"))[0];
  if (!body) throw new Error(`${label} 缺少公钥/签名主体行`);
  const raw = decodeBase64Strict(body, `${label} 主体`);
  const algorithm = raw.subarray(0, 2).toString("latin1");
  if (algorithm !== "Ed" && algorithm !== "ED") {
    throw new Error(`${label} 的算法标识不是 Ed/ED（实际为 ${JSON.stringify(algorithm)}）`);
  }
  return raw.subarray(2, 10).toString("hex").toUpperCase();
}

export function readTauriConfig() {
  const configPath = path.join(projectRoot, "src-tauri", "tauri.conf.json");
  const config = JSON.parse(fs.readFileSync(configPath, "utf8"));
  const updater = config.plugins?.updater ?? {};
  return {
    configPath,
    version: String(config.version),
    pubkey: String(updater.pubkey ?? ""),
    endpoints: Array.isArray(updater.endpoints) ? updater.endpoints : [],
    createUpdaterArtifacts: config.bundle?.createUpdaterArtifacts === true,
    productName: String(config.productName ?? ""),
  };
}

/** 从更新端点反推 GitHub 仓库，避免在多处重复写 owner/repo。 */
export function repoFromEndpoint(endpoint) {
  const match = /^https:\/\/github\.com\/([^/]+)\/([^/]+)\/releases\//.exec(endpoint ?? "");
  return match ? { owner: match[1], repo: match[2] } : null;
}

export function bundleDirs() {
  const release = path.join(projectRoot, "src-tauri", "target", "release");
  return {
    release,
    nsis: path.join(release, "bundle", "nsis"),
    msi: path.join(release, "bundle", "msi"),
  };
}

/** 收集 `*.sig` 与对应的安装包，判定更新产物的目标（NSIS 优先）。 */
export function collectUpdaterArtifacts() {
  const dirs = bundleDirs();
  const found = [];
  for (const [kind, dir] of [["nsis", dirs.nsis], ["msi", dirs.msi]]) {
    if (!fs.existsSync(dir)) continue;
    for (const entry of fs.readdirSync(dir)) {
      if (!entry.endsWith(".sig")) continue;
      const installer = path.join(dir, entry.slice(0, -4));
      if (!fs.existsSync(installer)) continue;
      found.push({ kind, installer, signature: path.join(dir, entry) });
    }
  }
  return found;
}

/** GitHub 上的资产名把空格换成点（历史发布的实际命名）。 */
export function releaseAssetName(fileName) {
  return fileName.replace(/ /g, ".");
}

/** 验证安装包实际字节，拒绝同版本重建后残留的旧签名。 */
export function verifyArtifactSignature(artifact, pubkey) {
  const body = (encoded) => Buffer.from(Buffer.from(encoded.trim(), "base64")
    .toString("utf8").split(/\r?\n/).find((line) => line && !line.startsWith("untrusted comment")), "base64");
  const key = body(pubkey);
  const signature = body(fs.readFileSync(artifact.signature, "utf8"));
  if (key.length !== 42 || signature.length !== 74 || !key.subarray(2, 10).equals(signature.subarray(2, 10))) {
    throw new Error("安装包签名与公钥不匹配");
  }
  const algorithm = signature.subarray(0, 2).toString("ascii");
  if (algorithm !== "Ed" && algorithm !== "ED") throw new Error("不支持的签名算法");
  const content = fs.readFileSync(artifact.installer);
  const message = algorithm === "ED" ? createHash("blake2b512").update(content).digest() : content;
  const publicKey = createPublicKey({
    key: Buffer.concat([Buffer.from("302a300506032b6570032100", "hex"), key.subarray(10)]),
    format: "der", type: "spki",
  });
  if (!verify(null, message, publicKey, signature.subarray(10))) throw new Error("安装包内容签名校验失败");
}

export function buildUpdaterManifest({ version, tag, owner, repo, artifact, notes, pubDate }) {
  const signature = fs.readFileSync(artifact.signature, "utf8").trim();
  const assetName = releaseAssetName(path.basename(artifact.installer));
  return {
    version,
    notes: notes ?? `R Package Command Center ${tag}`,
    pub_date: pubDate ?? new Date().toISOString().replace(/\.\d{3}Z$/, "Z"),
    platforms: {
      "windows-x86_64": {
        signature,
        url: `https://github.com/${owner}/${repo}/releases/download/${tag}/${assetName}`,
      },
    },
  };
}

function isValidPublicationDate(value) {
  if (typeof value !== "string") return false;
  const match = /^(\d{4})-(\d{2})-(\d{2})T([01]\d|2[0-3]):([0-5]\d):([0-5]\d)(?:\.\d+)?(?:Z|[+-](?:[01]\d|2[0-3]):[0-5]\d)$/i.exec(value);
  if (!match) return false;
  const [, yearText, monthText, dayText] = match;
  const year = Number(yearText);
  const month = Number(monthText);
  const day = Number(dayText);
  const leapYear = year % 4 === 0 && (year % 100 !== 0 || year % 400 === 0);
  const daysInMonth = [31, leapYear ? 29 : 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31];
  return month >= 1 && month <= 12 && day >= 1 && day <= daysInMonth[month - 1];
}

function isValidSemanticVersion(value) {
  if (typeof value !== "string") return false;
  const core = "(0|[1-9][0-9]*)";
  const identifiers = "[0-9A-Za-z-]+(?:\\.[0-9A-Za-z-]+)*";
  const pattern = new RegExp(`^${core}\\.${core}\\.${core}(?:-(${identifiers}))?(?:\\+${identifiers})?$`);
  const match = pattern.exec(value);
  if (!match || match[0] !== value) return false;
  return !match[4] || match[4].split(".").every((part) => !/^[0-9]+$/.test(part) || part === "0" || part[0] !== "0");
}

function isValidDownloadUrl(value) {
  if (typeof value !== "string" || !value.startsWith("https://")) return false;
  try {
    const url = new URL(value);
    return url.protocol === "https:" && Boolean(url.hostname) && !url.username && !url.password;
  } catch {
    return false;
  }
}

/** 校验清单结构；返回问题列表，空数组表示通过。 */
export function validateUpdaterManifest(manifest, { expectedVersion }) {
  const problems = [];
  if (!manifest || typeof manifest !== "object") return ["清单不是 JSON 对象"];
  if (!isValidSemanticVersion(manifest.version)) {
    problems.push("version 必须是有效的语义化版本号");
  }
  if (expectedVersion && typeof manifest.version === "string" && manifest.version !== expectedVersion) {
    problems.push(`version=${manifest.version} 与预期 ${expectedVersion} 不一致`);
  }
  if (!isValidPublicationDate(manifest.pub_date)) {
    problems.push("pub_date 必须是有效的带时区 RFC 3339 时间戳");
  }
  const platforms = manifest.platforms;
  if (!platforms || typeof platforms !== "object" || Array.isArray(platforms) || Object.keys(platforms).length === 0) {
    problems.push("platforms 必须是非空对象");
    return problems;
  }
  for (const [name, platform] of Object.entries(platforms)) {
    if (!platform || typeof platform !== "object" || Array.isArray(platform)) {
      problems.push(`platforms.${name} 必须是对象`);
      continue;
    }
    if (!platform?.url) problems.push(`platforms.${name} 缺少 url`);
    if (typeof platform.signature !== "string" || !platform.signature.trim()) {
      problems.push(`platforms.${name} 的 signature 必须是非空字符串`);
    }
    if (platform?.url && !isValidDownloadUrl(platform.url)) {
      problems.push(`platforms.${name} 的 url 不是有效的 HTTPS 地址`);
    }
  }
  return problems;
}
