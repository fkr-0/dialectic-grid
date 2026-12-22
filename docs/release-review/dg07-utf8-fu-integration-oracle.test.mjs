import test from "node:test";
import assert from "node:assert/strict";
import { analyzeGrid, createOpenAICompatibleProvider } from "../../web/analysis.mjs";

// Host-only stream oracle. Every fetch is injected; no endpoint is contacted.
const snapshot = {
  title: "DG07 oracle", rows: 1, columns: 1, revision: 1,
  cells: [{ thesis: "A claim", antithesis: "A counterclaim", synthesis: "A synthesis" }],
};
const now = () => "2026-11-21T00:00:00.000Z";
const semantic = (summary) => ({ choices: [{ message: { content: JSON.stringify({ summary }) } }] });
const bytes = (text) => new TextEncoder().encode(text);
const stream = (chunks, metrics) => new ReadableStream({
  pull(controller) {
    metrics.pulls++;
    if (!chunks.length) controller.close();
    else controller.enqueue(chunks.shift());
  },
});
function provider(fake, calls) {
  return createOpenAICompatibleProvider({
    endpoint: "https://invalid.example/v1", model: "offline-only",
    fetchImpl: async (_url, request) => {
      calls.push(request);
      return fake;
    },
    timeoutMs: 1000,
  });
}
function bodyOnly(text, status = 200) {
  const metrics = { pulls: 0, jsonCalls: 0, textCalls: 0 };
  const raw = bytes(text);
  const middle = Math.max(1, Math.floor(raw.byteLength / 2));
  const response = {
    ok: status >= 200 && status < 300, status,
    body: stream([raw.slice(0, middle), raw.slice(middle)], metrics),
    async json() { metrics.jsonCalls++; throw new Error("json() shim deliberately unavailable"); },
    async text() { metrics.textCalls++; throw new Error("text() shim deliberately unavailable"); },
  };
  return { response, metrics, byteLength: raw.byteLength };
}
test("valid stream-only envelope is NOT consumed via response.body", async () => {
  const fake = bodyOnly(JSON.stringify(semantic("ok")));
  const calls = [];
  await assert.rejects(analyzeGrid(snapshot, { provider: provider(fake.response, calls), now }), /json\(\) shim deliberately unavailable/);
  assert.equal(fake.metrics.jsonCalls, 1);
  assert.ok(fake.metrics.pulls <= 1); // ReadableStream's built-in prefetch is not application consumption
  assert.equal(calls.length, 1);
  assert.equal(JSON.parse(calls[0].body).response_format.type, "json_object");
});
test("astral Unicode makes UTF-8 byte length exceed JS code-unit length but no byte cap is enforced", async () => {
  const astral = "🧪".repeat(100_000);
  const envelope = JSON.stringify(semantic(astral));
  const raw = bytes(envelope);
  assert.ok(raw.byteLength > envelope.length);
  const pulls = { count: 0 };
  const fake = {
    ok: true, status: 200,
    body: new ReadableStream({ pull(c) { pulls.count++; c.enqueue(raw); c.close(); } }),
    async json() { return semantic(astral); },
  };
  const report = await analyzeGrid(snapshot, { provider: provider(fake, []), now });
  assert.equal(report.engine.mode, "hybrid-api");
  assert.ok(report.semanticProvider.summary.length <= 4000); // post-parse semantic truncation
  assert.ok(pulls.count <= 1); // Native pull may prefetch without a reader
});
test("invalid raw-byte transport chunks are invisible when json() shim returns parsed object", async () => {
  const metrics = { pulls: 0 };
  const fake = {
    ok: true, status: 200,
    body: stream([Uint8Array.of(0xc3, 0x28, 0xff)], metrics),
    async json() { return semantic("shim accepted despite malformed wire"); },
  };
  const report = await analyzeGrid(snapshot, { provider: provider(fake, []), now });
  assert.equal(report.semanticProvider.summary, "shim accepted despite malformed wire");
  assert.ok(metrics.pulls <= 1); // No application reader is acquired
});
test("non-OK HTTP body-only stream falls through to text() and embeds shim errors only as status", async () => {
  const fake = bodyOnly("private server detail 🧪".repeat(10000), 503);
  await assert.rejects(analyzeGrid(snapshot, { provider: provider(fake.response, []), now }), /^Error: AI endpoint failed with HTTP 503$/);
  assert.equal(fake.metrics.textCalls, 1);
  assert.ok(fake.metrics.pulls <= 1); // ReadableStream's built-in prefetch is not application consumption
});
test("JSON-only compatibility succeeds while absence of json() fails, without local fallback", async () => {
  const calls = [];
  const compat = { ok: true, status: 200, async json() { return semantic("compatible"); } };
  const result = await analyzeGrid(snapshot, { provider: provider(compat, calls), now });
  assert.equal(result.engine.mode, "hybrid-api");
  assert.equal(result.semanticProvider.summary, "compatible");
  assert.equal(calls.length, 1);
  const failed = { ok: true, status: 200, body: stream([bytes("{}")], { pulls: 0 }) };
  await assert.rejects(analyzeGrid(snapshot, { provider: provider(failed, []), now }), /response\.json is not a function/);
  const local = await analyzeGrid(snapshot, { now });
  assert.equal(local.engine.mode, "local");
  assert.equal(local.semanticProvider, null);
});
