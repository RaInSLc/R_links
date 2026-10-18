const http = require("node:http");

const PORT = Number(process.env.AI_MOCK_PORT || 7864);
const API_KEY = process.env.AI_MOCK_KEY || "test-key";
const MODEL = "hy3";

function sendJson(response, status, body) {
  const payload = JSON.stringify(body);
  response.writeHead(status, {
    "content-type": "application/json; charset=utf-8",
    "content-length": Buffer.byteLength(payload),
  });
  response.end(payload);
}

function authorized(request) {
  return request.headers.authorization === `Bearer ${API_KEY}`;
}

const server = http.createServer((request, response) => {
  if (!authorized(request)) {
    sendJson(response, 401, { error: { message: "invalid api key" } });
    return;
  }
  if (request.method === "GET" && request.url === "/v1/models") {
    sendJson(response, 200, { object: "list", data: [{ id: MODEL, object: "model", owned_by: "local" }] });
    return;
  }
  if (request.method === "POST" && request.url === "/v1/chat/completions") {
    let body = "";
    request.setEncoding("utf8");
    request.on("data", (chunk) => { body += chunk; });
    request.on("end", () => {
      try {
        const parsed = JSON.parse(body);
        if (parsed.model !== MODEL || !Array.isArray(parsed.messages)) {
          sendJson(response, 400, { error: { message: "model or messages invalid" } });
          return;
        }
        sendJson(response, 200, {
          id: "mock-completion",
          object: "chat.completion",
          model: MODEL,
          choices: [{ index: 0, message: { role: "assistant", content: "mock hy3 analysis ok" }, finish_reason: "stop" }],
        });
      } catch {
        sendJson(response, 400, { error: { message: "invalid json" } });
      }
    });
    return;
  }
  sendJson(response, 404, { error: { message: "not found" } });
});

async function requestJson(url, options) {
  const response = await fetch(url, options);
  const body = await response.json();
  if (!response.ok) throw new Error(`${response.status}: ${JSON.stringify(body)}`);
  return body;
}

async function selfTest() {
  await new Promise((resolve, reject) => server.listen(PORT, "127.0.0.1", resolve).once("error", reject));
  try {
    const headers = { authorization: `Bearer ${API_KEY}` };
    const models = await requestJson(`http://127.0.0.1:${PORT}/v1/models`, { headers });
    if (models.data?.[0]?.id !== MODEL) throw new Error("模型列表未返回 hy3");
    const completion = await requestJson(`http://127.0.0.1:${PORT}/v1/chat/completions`, {
      method: "POST",
      headers: { ...headers, "content-type": "application/json" },
      body: JSON.stringify({ model: MODEL, messages: [{ role: "user", content: "test" }] }),
    });
    if (completion.choices?.[0]?.message?.content !== "mock hy3 analysis ok") throw new Error("回答内容不匹配");
    console.log(`AI mock protocol test passed: ${MODEL}`);
  } finally {
    server.close();
  }
}

if (process.argv.includes("--self-test")) selfTest().catch((error) => { console.error(error.message); process.exitCode = 1; });
else server.listen(PORT, "127.0.0.1", () => console.log(`AI mock server listening on http://127.0.0.1:${PORT}/v1`));
