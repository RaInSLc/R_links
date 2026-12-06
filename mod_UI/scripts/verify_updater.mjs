import fs from "node:fs";
import path from "node:path";
import { spawnSync } from "node:child_process";
import { pathToFileURL } from "node:url";
import {
  collectUpdaterArtifacts,
  minisignKeyId,
  projectRoot,
  readTauriConfig,
  validateUpdaterManifest,
  verifyArtifactSignature,
} from "./updater_manifest.mjs";

const argv = process.argv.slice(2);
const preRelease = argv.includes("--pre-release");
const strictRemote = argv.includes("--strict") || argv.includes("--post-release");
const MAX_REMOTE_ARTIFACT_BYTES = 512 * 1024 * 1024;

const results = [];
let failed = false;
const record = (ok, label, detail) => {
  results.push({ ok, label, detail });
  if (!ok) failed = true;
};

/**
 * 逐环验证「点检查更新 → 下载 → 验签 → 安装」这条链路是否闭环。
 * 这一环此前完全缺失：配置写坏、清单没生成、密钥不匹配都不会让
 * 构建或发布报错，用户端只会看到一句笼统的失败提示。
 */
function verifyConfig(config) {
  let keyId = null;
  try {
    keyId = minisignKeyId(config.pubkey, "updater.pubkey");
    record(true, "签名公钥可解析", `key id ${keyId}`);
  } catch (error) {
    record(false, "签名公钥可解析", `${error.message}；该公钥下任何更新包都无法通过验签`);
  }
  record(
    config.createUpdaterArtifacts,
    "bundle.createUpdaterArtifacts = true",
    config.createUpdaterArtifacts ? "会产出 .sig 与 latest.json" : "不会产出 .sig，发布流程无法生成 latest.json",
  );
  record(config.endpoints.length > 0, "已配置更新端点", config.endpoints[0] ?? "缺少 plugins.updater.endpoints");
  return keyId;
}

function parseManifestJson(text) {
  try {
    return JSON.parse(text);
  } catch (error) {
    if (error instanceof SyntaxError) throw new SyntaxError("latest.json 不是有效的 JSON，正文未回显");
    throw error;
  }
}

function readLocalManifest(manifestPath) {
  const maxBytes = 1024 * 1024;
  const fd = fs.openSync(manifestPath, "r");
  let primaryError;
  try {
    const buffer = Buffer.alloc(maxBytes + 1);
    let bytes = 0;
    while (bytes < buffer.length) {
      const count = fs.readSync(fd, buffer, bytes, buffer.length - bytes, null);
      if (count === 0) break;
      bytes += count;
    }
    if (bytes > maxBytes) throw new Error(`latest.json 超过 ${maxBytes} 字节限制`);
    return parseManifestJson(new TextDecoder("utf-8", { fatal: true }).decode(buffer.subarray(0, bytes)));
  } catch (error) {
    primaryError = error;
    throw error;
  } finally {
    try {
      fs.closeSync(fd);
    } catch (closeError) {
      if (primaryError) {
        throw new AggregateError([primaryError, closeError], `${primaryError.message}；关闭文件失败：${closeError.message}`);
      }
      throw closeError;
    }
  }
}

export function verifyLocalArtifacts(config, keyId, {
  artifacts = collectUpdaterArtifacts(),
  manifestPath = path.join(projectRoot, "..", "release", "latest.json"),
  report = record,
} = {}) {
  if (artifacts.length === 0) {
    console.log("本地尚无 .sig 产物（尚未做签名构建），跳过本地签名校验。");
  }
  for (const artifact of artifacts) {
    const name = path.basename(artifact.installer);
    try {
      verifyArtifactSignature(artifact, config.pubkey);
      const sigKeyId = minisignKeyId(fs.readFileSync(artifact.signature, "utf8"), `${name} 的签名`);
      report(
        !keyId || sigKeyId === keyId,
        `本地签名与公钥匹配（${name}）`,
        `签名 key id ${sigKeyId}${keyId ? ` / 公钥 ${keyId}` : ""}`,
      );
    } catch (error) {
      report(false, `本地签名可解析（${name}）`, error.message);
    }
  }
  if (!fs.existsSync(manifestPath)) {
    console.log("release/latest.json 不存在（尚未生成），跳过本地清单校验。");
    return;
  }
  let manifest;
  try {
    manifest = readLocalManifest(manifestPath);
  } catch (error) {
    report(false, "本地 latest.json 可读取并解析", `${manifestPath}：${error.message}`);
    return;
  }
  const problems = validateUpdaterManifest(manifest, { expectedVersion: config.version });
  if (problems.length === 0 && !manifest.platforms["windows-x86_64"]) {
    problems.push("缺少 platforms.windows-x86_64");
  }
  report(problems.length === 0, "本地 latest.json 结构合法", problems.join("；") || manifestPath);
}

function verifySigningKeyMatchesPubkey(keyId) {
  const keyPath = (process.env.TAURI_SIGNING_PRIVATE_KEY_PATH || "").trim();
  const keyValue = (process.env.TAURI_SIGNING_PRIVATE_KEY || "").trim();
  if (!keyPath && !keyValue) {
    console.log("未提供签名私钥，跳过「私钥 ↔ 公钥一致性」校验（这是最值得先做的一步）。");
    return;
  }
  const probeRoot = path.join(projectRoot, "报告", "ai_codes");
  fs.mkdirSync(probeRoot, { recursive: true });
  const probeDir = fs.mkdtempSync(path.join(probeRoot, "updater_probe_"));
  const probe = path.join(probeDir, "probe.txt");
  fs.writeFileSync(probe, "probe", "utf8");
  try {
    const args = [path.join(projectRoot, "node_modules", "@tauri-apps", "cli", "tauri.js"), "signer", "sign"];
    if (keyPath) args.push("-f", keyPath);
    else args.push("-k", keyValue);
    args.push("-p", process.env.TAURI_SIGNING_PRIVATE_KEY_PASSWORD ?? "");
    args.push(probe);
    const result = spawnSync(process.execPath, args, { encoding: "utf8" });
    if (result.status !== 0) {
      record(false, "私钥 ↔ 公钥一致性", `${(result.stdout || result.stderr || "").trim().slice(0, 200)}`);
      return;
    }
    try {
      const sigKeyId = minisignKeyId(fs.readFileSync(`${probe}.sig`, "utf8"), "探针签名");
      record(
        !keyId || sigKeyId === keyId,
        "私钥 ↔ 公钥一致性",
        `签名 key id ${sigKeyId}${keyId ? ` / 公钥 ${keyId}` : ""}${sigKeyId === keyId ? "" : "（不匹配：发布后用户端必然验签失败）"}`,
      );
    } catch (error) {
      record(false, "私钥 ↔ 公钥一致性", error.message);
    }
  } finally {
    fs.rmSync(probe, { force: true });
    fs.rmSync(`${probe}.sig`, { force: true });
    fs.rmSync(probeDir, { recursive: true, force: true });
  }
}

/** 比较合法语义版本的优先级，忽略构建元数据。 */
export function compareVersions(left, right) {
  const parse = (value) => {
    const version = String(value).split("+", 1)[0];
    const separator = version.indexOf("-");
    return separator < 0
      ? { core: version.split("."), pre: [] }
      : { core: version.slice(0, separator).split("."), pre: version.slice(separator + 1).split(".") };
  };
  const compare = (a, b) => a === b ? 0 : a > b ? 1 : -1;
  const a = parse(left);
  const b = parse(right);
  for (let index = 0; index < 3; index += 1) {
    const order = compare(BigInt(a.core[index]), BigInt(b.core[index]));
    if (order) return order;
  }
  if (!a.pre.length || !b.pre.length) return compare(b.pre.length > 0, a.pre.length > 0);
  for (let index = 0; index < Math.min(a.pre.length, b.pre.length); index += 1) {
    const x = a.pre[index];
    const y = b.pre[index];
    const xNumeric = /^[0-9]+$/.test(x);
    const yNumeric = /^[0-9]+$/.test(y);
    const order = xNumeric && yNumeric ? compare(BigInt(x), BigInt(y))
      : xNumeric !== yNumeric ? (xNumeric ? -1 : 1) : compare(x, y);
    if (order) return order;
  }
  return compare(a.pre.length, b.pre.length);
}

export async function readManifestJson(response) {
  const maxBytes = 1024 * 1024;
  if (!response.body) return parseManifestJson("");
  const reader = response.body.getReader();
  const decoder = new TextDecoder("utf-8", { fatal: true });
  const parts = [];
  const buffer = new Uint8Array(16384);
  let buffered = 0;
  let bytes = 0;
  try {
    while (true) {
      const { done, value } = await reader.read();
      if (done) break;
      bytes += value.byteLength;
      if (bytes > maxBytes) throw new Error(`latest.json 超过 ${maxBytes} 字节限制`);
      for (let offset = 0; offset < value.byteLength;) {
        const count = Math.min(buffer.length - buffered, value.byteLength - offset);
        buffer.set(value.subarray(offset, offset + count), buffered);
        buffered += count;
        offset += count;
        if (buffered === buffer.length) {
          parts.push(decoder.decode(buffer, { stream: true }));
          buffered = 0;
        }
      }
    }
  } catch (error) {
    try {
      await reader.cancel();
    } catch {
      // 保留原始超限或读取错误。
    }
    throw error;
  } finally {
    reader.releaseLock();
  }
  parts.push(decoder.decode(buffer.subarray(0, buffered)));
  return parseManifestJson(parts.join(""));
}

async function readResponseBytes(response, maxBytes) {
  if (!response.body) {
    if (typeof response.arrayBuffer !== "function") throw new Error("响应缺少可读取正文");
    const buffer = Buffer.from(await response.arrayBuffer());
    if (buffer.length > maxBytes) throw new Error(`更新安装包超过 ${maxBytes} 字节限制`);
    return buffer;
  }
  const reader = response.body.getReader();
  const chunks = [];
  let bytes = 0;
  try {
    while (true) {
      const { done, value } = await reader.read();
      if (done) break;
      bytes += value.byteLength;
      if (bytes > maxBytes) throw new Error(`更新安装包超过 ${maxBytes} 字节限制`);
      chunks.push(Buffer.from(value));
    }
  } catch (error) {
    try {
      await reader.cancel();
    } catch {
      // 保留原始读取错误或大小超限错误。
    }
    throw error;
  } finally {
    reader.releaseLock();
  }
  return Buffer.concat(chunks, bytes);
}

async function downloadAndVerifyRemoteArtifact(config, platform, fetchImpl, timeoutMs) {
  const response = await fetchImpl(platform.url, {
    method: "GET",
    redirect: "follow",
    signal: AbortSignal.timeout(timeoutMs),
  });
  if (!response.ok) {
    try {
      await response.body?.cancel();
    } catch {
      // 保留 HTTP 失败结果。
    }
    throw new Error(`资产返回 HTTP ${response.status}`);
  }
  const content = await readResponseBytes(response, MAX_REMOTE_ARTIFACT_BYTES);
  const workRoot = path.join(projectRoot, "报告", "ai_codes");
  fs.mkdirSync(workRoot, { recursive: true });
  const tempDir = fs.mkdtempSync(path.join(workRoot, "updater_remote_"));
  const installer = path.join(tempDir, "installer.bin");
  const signature = path.join(tempDir, "installer.sig");
  try {
    fs.writeFileSync(installer, content);
    fs.writeFileSync(signature, platform.signature, "utf8");
    verifyArtifactSignature({ installer, signature }, config.pubkey);
    return content.length;
  } finally {
    fs.rmSync(tempDir, { recursive: true, force: true });
  }
}

function displayEndpoint(value) {
  try {
    const url = new URL(value);
    url.username = "";
    url.password = "";
    url.search = "";
    url.hash = "";
    return url.href;
  } catch {
    return "[无效端点地址]";
  }
}

function displayRequestError(error) {
  let message = "请求失败（未提供有效错误消息）";
  try {
    if (typeof error === "string") message = error;
    else if (typeof error?.message === "string") message = error.message;
  } catch {
    // 错误对象的属性访问也可能失败，保留稳定提示。
  }
  const cleaned = (message || "请求失败（错误消息为空）")
    .replace(/https?:\/\/[^\s]+/gi, (url) => displayEndpoint(url))
    .replace(/[\u0000-\u001f\u007f-\u009f\u2028\u2029]/gu, " ");
  return cleaned.length > 512 ? `${cleaned.slice(0, 511)}…` : cleaned;
}

export async function verifyRemote(config, {
  fetchImpl = fetch,
  report = record,
  timeoutMs = 15000,
  strict = false,
} = {}) {
  for (const [endpointIndex, endpoint] of config.endpoints.entries()) {
    if (typeof endpoint !== "string" || !endpoint.trim()) {
      report(false, "更新端点格式合法", "更新端点必须是非空字符串");
      continue;
    }
    const signal = AbortSignal.timeout(timeoutMs);
    const endpointLabel = displayEndpoint(endpoint);
    let response;
    try {
      response = await fetchImpl(endpoint, { redirect: "follow", signal });
    } catch (error) {
      const message = displayRequestError(error);
      report(!strict, "更新端点可达", `${endpointLabel}：${message}`);
      continue;
    }
    if (!response.ok) {
      try {
        await response.body?.cancel();
      } catch {
        // 响应体可能已被超时中止，清理失败不阻断后续端点检查。
      }
      report(
        !strict,
        "更新端点存在 latest.json",
        `${endpointLabel} 返回 HTTP ${response.status}；应用内检查更新只会得到「缺少 latest.json 自动更新清单」`,
      );
      continue;
    }
    report(true, "更新端点存在 latest.json", endpointLabel);
    let manifest;
    try {
      manifest = await readManifestJson(response);
    } catch (error) {
      report(false, "远端 latest.json 可解析", `端点 #${endpointIndex + 1}：${displayRequestError(error)}`);
      continue;
    }
    const problems = validateUpdaterManifest(manifest, {});
    report(problems.length === 0, "远端 latest.json 结构合法", problems.join("；") || `version ${manifest.version}`);
    if (problems.length) continue;
    const versionOrder = compareVersions(manifest.version, config.version);
    report(
      versionOrder >= 0 || !strict,
      "远端版本不落后于本地",
      `远端 ${manifest.version} / 本地 ${config.version}`
        + (versionOrder > 0 ? "（有可用更新）" : versionOrder === 0 ? "（版本优先级相同，无需更新）" : "（远端版本落后）"),
    );
    const platform = manifest.platforms?.["windows-x86_64"];
    if (!platform) {
      report(false, "清单包含目标平台", `${endpointLabel} 缺少 platforms.windows-x86_64`);
      continue;
    }
    if (platform?.url) {
      if (strict) {
        try {
          const size = await downloadAndVerifyRemoteArtifact(config, platform, fetchImpl, timeoutMs);
          report(true, "清单指向的安装包可下载并可验签", `${displayEndpoint(platform.url)} → ${size} 字节`);
        } catch (error) {
          report(false, "清单指向的安装包可下载并可验签", `${displayEndpoint(platform.url)}：${displayRequestError(error)}`);
        }
        continue;
      }
      let probe = await fetchImpl(platform.url, {
        method: "HEAD", redirect: "follow", signal: AbortSignal.timeout(timeoutMs),
      }).catch((error) => ({ ok: false, status: displayRequestError(error) }));
      if (probe.status === 405 || probe.status === 501) {
        try {
          await probe.body?.cancel();
        } catch {
          // HEAD 响应体清理失败不阻止兼容探测。
        }
        probe = await fetchImpl(platform.url, {
          method: "GET", headers: { Range: "bytes=0-0" },
          redirect: "follow", signal: AbortSignal.timeout(timeoutMs),
        }).catch((error) => ({ ok: false, status: displayRequestError(error) }));
        try {
          await probe.body?.cancel();
        } catch {
          // 服务端可能忽略 Range，不读取安装包正文，取消失败仍记录探测结果。
        }
      }
      const downloadable = probe.ok === true && (probe.status === 200 || probe.status === 206);
      report(downloadable, "清单指向的安装包可下载", `${displayEndpoint(platform.url)} → ${probe.status}`);
    }
  }
}

export function successConclusion(releaseMode = preRelease, strict = !releaseMode || strictRemote) {
  if (!strict && releaseMode) return "结论：发布前检查通过；远端更新资产下载验签仍未确认，请在发布后运行严格模式验证。";
  return "结论：配置、清单、资产下载及签名验签检查全部通过。";
}

export function failureConclusion() {
  return "结论：检查未全部通过，请按上文失败项排查；具体影响以对应检查结果为准，不能据此统一判定应用内更新必然失败。";
}

async function main() {
  const config = readTauriConfig();
  console.log(`本地版本：${config.version}${preRelease ? "（发布前校验模式）" : ""}\n`);
  const keyId = verifyConfig(config);
  verifyLocalArtifacts(config, keyId);
  verifySigningKeyMatchesPubkey(keyId);
  const strict = !preRelease || strictRemote;
  await verifyRemote(config, { strict });

  console.log("检查结果：");
  for (const item of results) {
    console.log(`${item.ok ? "  [通过]" : "  [失败]"} ${item.label} — ${item.detail}`);
  }
  if (failed) {
    console.log(`\n${failureConclusion()}`);
    process.exit(1);
  }
  console.log(`\n${successConclusion(preRelease, strict)}`);
}

if (process.argv[1] && import.meta.url === pathToFileURL(path.resolve(process.argv[1])).href) {
  main().catch((error) => {
    console.error(error);
    process.exit(1);
  });
}
