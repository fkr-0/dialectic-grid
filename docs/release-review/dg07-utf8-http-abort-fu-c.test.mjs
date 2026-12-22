import test from "node:test";
import assert from "node:assert/strict";
import { createOpenAICompatibleProvider } from "../../web/analysis.mjs";

// No network: all fetches are injected. We call the provider directly to isolate HTTP behavior.
const enc = new TextEncoder();
const input = { snapshot: { title: "fixture", rows: 1, columns: 1, revision: 1, cells: [{ thesis: "A", antithesis: "B", synthesis: "C" }] }, localReport: { cells: [] } };
function make(responseFactory, timeoutMs = 30) {
  const requests = [];
  const p = createOpenAICompatibleProvider({
    endpoint: "https://invalid.example/v1", model: "offline",
    timeoutMs, fetchImpl: async (_url, request) => {
      requests.push(request);
      return responseFactory(request);
    },
  });
  return { run: () => p.analyze(input), requests };
}
const errorFor = (status) => new RegExp("AI endpoint failed with HTTP " + status);
const delay = (ms) => new Promise((resolve) => setTimeout(resolve, ms));

test("native Response 400: astral detail is fully consumed before 240-character excerpt", async () => {
  const detail = "🧪".repeat(120_000);
  const raw = enc.encode(detail);
  const response = new Response(raw, { status: 400 });
  const { run } = make(() => response);
  await assert.rejects(run(), (e) => {
    assert.match(e.message, errorFor(400));
    assert.ok(e.message.length < 280);
    return true;
  });
  assert.equal(response.bodyUsed, true);
  assert.equal(raw.byteLength, 480_000);
  assert.equal(detail.length, 240_000);
});

test("native Response 503: byte-stream reads all chunks; no application cancellation", async () => {
  const metrics = { delivered: 0, cancelled: 0 };
  const chunk = enc.encode("🧪".repeat(30_000));
  const body = new ReadableStream({
    start(controller) {
      for (let i = 0; i < 4; i++) {
        controller.enqueue(chunk);
        metrics.delivered += chunk.byteLength;
      }
      controller.close();
    },
    cancel() { metrics.cancelled++; },
  });
  const response = new Response(body, { status: 503 });
  await assert.rejects(make(() => response).run(), errorFor(503));
  assert.equal(metrics.delivered, 480_000);
  assert.equal(metrics.cancelled, 0);
  assert.equal(response.bodyUsed, true);
});

test("duck-typed 400: text() may return arbitrary megabytes, independent of body", async () => {
  const detail = "🧪".repeat(300_000);
  let textCalls = 0;
  let readerCalls = 0;
  const fake = {
    ok: false, status: 400,
    body: { getReader() { readerCalls++; throw new Error("unexpected reader"); } },
    async text() { textCalls++; return detail; },
  };
  const error = await make(() => fake).run().catch((e) => e);
  assert.match(error.message, errorFor(400));
  assert.ok(error.message.length < 280);
  assert.equal(textCalls, 1);
  assert.equal(readerCalls, 0);
  assert.equal(enc.encode(detail).byteLength, 1_200_000);
});

test("rejected text(): status survives and rejection detail is suppressed", async () => {
  let calls = 0;
  const fake = { ok: false, status: 503, async text() {
    calls++; throw new Error("SECRET diagnostic failure");
  } };
  await assert.rejects(make(() => fake).run(), (e) => {
    assert.equal(e.message, "AI endpoint failed with HTTP 503");
    return true;
  });
  assert.equal(calls, 1);
});

test("abort-aware duck-typed text(): timeout is caught as swallowed diagnostic rejection", async () => {
  let observed = 0;
  const fixture = make(({ signal }) => ({
    ok: false, status: 503,
    text: () => new Promise((_resolve, reject) => {
      signal.addEventListener("abort", () => {
        observed++;
        reject(Object.assign(new Error("aborted read"), { name: "AbortError" }));
      }, { once: true });
    }),
  }), 15);
  await assert.rejects(fixture.run(), errorFor(503));
  assert.equal(observed, 1);
  assert.equal(fixture.requests[0].signal.aborted, true);
});

test("abort-unaware duck-typed text(): timeout does not settle pending body read", async () => {
  let release;
  const pending = new Promise((resolve) => { release = resolve; });
  const fixture = make(() => ({ ok: false, status: 503, text: () => pending }), 10);
  let settled = false;
  const run = fixture.run().finally(() => { settled = true; });
  await delay(45);
  assert.equal(fixture.requests[0].signal.aborted, true);
  assert.equal(settled, false);
  release("delayed detail");
  await assert.rejects(run, errorFor(503));
  assert.equal(settled, true);
});

test("native Response 503 with injected signal: AbortController alone does not cancel detached body", async () => {
  let release;
  let cancelled = 0;
  const body = new ReadableStream({
    start(controller) { release = () => controller.close(); },
    cancel() { cancelled++; },
  }, { highWaterMark: 0 });
  const response = new Response(body, { status: 503 });
  const fixture = make(() => response, 10);
  let settled = false;
  const run = fixture.run().finally(() => { settled = true; });
  await delay(45);
  assert.equal(fixture.requests[0].signal.aborted, true);
  assert.equal(settled, false);
  assert.equal(cancelled, 0);
  release();
  await assert.rejects(run, errorFor(503));
  assert.equal(settled, true);
});
