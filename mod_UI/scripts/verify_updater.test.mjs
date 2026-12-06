import test from "node:test";
import assert from "node:assert/strict";
import { verifyRemote } from "./verify_updater.mjs";

const baseConfig = {
  version: "0.2.47",
  pubkey: "",
  endpoints: ["https://github.com/RaInSLc/R_links/releases/latest/download/latest.json"],
};

test("strict 模式（默认 / --post-release）下远端返回 HTTP 404 必须判失败", async () => {
  const reports = [];
  await verifyRemote(baseConfig, {
    strict: true,
    fetchImpl: async () => ({
      ok: false,
      status: 404,
      body: { cancel: async () => {} },
    }),
    report: (ok, label, detail) => reports.push({ ok, label, detail }),
  });
  assert.equal(reports.length, 1);
  assert.equal(reports[0].ok, false);
  assert.equal(reports[0].label, "更新端点存在 latest.json");
  assert.match(reports[0].detail, /HTTP 404/);
});

test("strict 模式下远端网络异常或超时必须判失败", async () => {
  const reports = [];
  await verifyRemote(baseConfig, {
    strict: true,
    fetchImpl: async () => {
      throw new Error("network timeout");
    },
    report: (ok, label, detail) => reports.push({ ok, label, detail }),
  });
  assert.equal(reports.length, 1);
  assert.equal(reports[0].ok, false);
  assert.equal(reports[0].label, "更新端点可达");
  assert.match(reports[0].detail, /network timeout/);
});

test("非 strict 模式（--pre-release）下远端 404 与超时允许宽松通过", async () => {
  const notFoundReports = [];
  await verifyRemote(baseConfig, {
    strict: false,
    fetchImpl: async () => ({
      ok: false,
      status: 404,
      body: { cancel: async () => {} },
    }),
    report: (ok, label, detail) => notFoundReports.push({ ok, label, detail }),
  });
  assert.equal(notFoundReports.length, 1);
  assert.equal(notFoundReports[0].ok, true);

  const timeoutReports = [];
  await verifyRemote(baseConfig, {
    strict: false,
    fetchImpl: async () => {
      throw new Error("ETIMEDOUT");
    },
    report: (ok, label, detail) => timeoutReports.push({ ok, label, detail }),
  });
  assert.equal(timeoutReports.length, 1);
  assert.equal(timeoutReports[0].ok, true);
});

