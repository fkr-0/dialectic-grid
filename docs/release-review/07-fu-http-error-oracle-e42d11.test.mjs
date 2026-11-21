import { test } from "node:test";
import assert from "node:assert/strict";
import { analyzeGrid, createOpenAICompatibleProvider } from "../../web/analysis.mjs";

const secret = "sk_TEST_SECRET_DO_NOT_EMIT";
const snapshot = { title: "HTTP oracle", rows: 1, columns: 1, revision: 7,
  cells: [{ thesis: "All solutions are perfect.", antithesis: "Evidence disagrees.", synthesis: "" }] };
const provider = (fetchImpl, timeoutMs = 100) => createOpenAICompatibleProvider({
  endpoint: "https://example.invalid/v1", model: "offline", apiKey: secret, fetchImpl, timeoutMs,
});
const run = (p) => analyzeGrid(snapshot, { provider: p, now: () => "fixed" });
async function assertFallback(p) {
  const actual = await run(p), local = await run(null);
  assert.equal(actual.providerError, "Remote analysis unavailable; local results preserved (invalid response or connection failure).");
  assert.equal(actual.semanticProvider, null);
  assert.equal(actual.engine.mode, "local");
  assert.equal(actual.grid.revision, 7);
  assert.deepEqual(actual.cells, local.cells);
  assert.deepEqual(actual.totals, local.totals);
  assert.doesNotMatch(JSON.stringify(actual), /sk_TEST_SECRET_DO_NOT_EMIT|secret diagnostic/);
}

for (const status of [400, 503]) {
  test(`HTTP ${status}: 2MiB+ diagnostic is fully read before 240-char excerpt`, async () => {
    const huge = "secret diagnostic " + secret + "x".repeat(2 * 1024 * 1024);
    let reads = 0, delivered = 0;
    const p = provider(async () => ({ ok: false, status, text: async () => {
      reads++; delivered = huge.length; return huge;
    } }));
    await assert.rejects(p.analyze({ snapshot, localReport: await run(null) }), (error) => {
      assert.match(error.message, new RegExp(`HTTP ${status}`));
      assert.ok(error.message.length < 300);
      assert.ok(error.message.includes(secret), "raw internal error retains secret, unlike public report");
      return true;
    });
    assert.equal(reads, 1);
    assert.ok(delivered > 2 * 1024 * 1024);
    await assertFallback(p);
  });
}
test("HTTP 400 absent text(): generic fallback", async () => {
  const p = provider(async () => ({ ok: false, status: 400 }));
  await assert.rejects(p.analyze({ snapshot, localReport: await run(null) }), /HTTP 400/);
  await assertFallback(p);
});
test("HTTP 503 text() rejects: generic fallback", async () => {
  await assertFallback(provider(async () => ({
    ok: false, status: 503, text: () => Promise.reject(new Error("secret diagnostic " + secret)),
  })));
});
test("HTTP 400 text() throws synchronously: generic fallback", async () => {
  await assertFallback(provider(async () => ({
    ok: false, status: 400, text() { throw Error("secret diagnostic " + secret); },
  })));
});
test("HTTP 503 stream-backed text() rejection: generic fallback", async () => {
  await assertFallback(provider(async () => ({
    ok: false, status: 503, text: async () => { throw Error("stream failed: secret diagnostic " + secret); },
  })));
});
test("HTTP 503 hanging text(): abort signal fires but analysis fails to settle", async () => {
  let signal;
  const p = provider(async (_url, init) => {
    signal = init.signal;
    return { ok: false, status: 503, text: () => new Promise(() => {}) };
  }, 5);
  const pending = run(p);
  const winner = await Promise.race([
    pending.then(() => "settled", () => "rejected"),
    new Promise((resolve) => setTimeout(() => resolve("pending"), 40)),
  ]);
  assert.equal(winner, "pending");
  assert.equal(signal.aborted, true);
});
