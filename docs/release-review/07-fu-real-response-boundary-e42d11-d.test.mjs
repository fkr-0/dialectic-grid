import test from "node:test";
import assert from "node:assert/strict";
import { createOpenAICompatibleProvider, analyzeGrid } from "../../web/analysis.mjs";

const LIMIT = 256 * 1024;
const snapshot = { title: "UTF-8 boundary", rows: 1, columns: 1, revision: 0,
  cells: [{ thesis: "A claim should be tested.", antithesis: "", synthesis: "" }] };
const now = () => "2026-11-21T00:00:00.000Z";
const encoder = new TextEncoder();
const envelope = (summary) => JSON.stringify({ choices: [{ message: { content: JSON.stringify({
  summary, unsupportedClaims: [], fallacies: [], counterarguments: [],
  evidenceAssessment: [], strengtheningSuggestions: [],
}) } }] });
function responseFromBytes(bytes, splitAt = []) {
  let start = 0;
  const parts = [];
  for (const end of [...splitAt, bytes.length]) {
    parts.push(bytes.slice(start, end));
    start = end;
  }
  let reads = 0;
  const body = new ReadableStream({ pull(controller) {
    if (reads < parts.length) controller.enqueue(parts[reads++]);
    else controller.close();
  } });
  return { response: new Response(body, { status: 200,
    headers: { "content-type": "application/json; charset=utf-8" } }), reads: () => reads };
}
async function invoke(fetchImpl) {
  let calls = 0;
  const provider = createOpenAICompatibleProvider({
    endpoint: "https://example.invalid/v1", model: "offline",
    fetchImpl: async (...args) => { calls++; return fetchImpl(...args); },
  });
  const report = await analyzeGrid(snapshot, { provider, now });
  assert.equal(calls, 1);
  assert.equal(report.grid.revision, 0);
  assert.equal(report.totals.cells, 1);
  return report;
}
test("native Response.text joins split UTF-8 multibyte boundaries", async () => {
  const summary = "é — 漢 🙂 end";
  const bytes = encoder.encode(envelope(summary));
  const marker = encoder.encode("🙂");
  const at = bytes.findIndex((_, i) => marker.every((v, j) => bytes[i + j] === v));
  assert.ok(at > 0);
  const fixture = responseFromBytes(bytes, [at + 1, at + 2, at + 3]);
  const report = await invoke(() => fixture.response);
  assert.equal(report.engine.mode, "hybrid-api");
  assert.equal(report.semanticProvider.summary, summary);
  assert.equal(fixture.reads(), 4);
});
test("native malformed byte sequence decodes as replacement, not byte-preserving text", async () => {
  const prefix = encoder.encode(envelope("before "));
  const needle = encoder.encode("before ");
  const at = prefix.findIndex((_, i) => needle.every((v, j) => prefix[i + j] === v));
  assert.ok(at >= 0);
  const bytes = new Uint8Array(prefix.length + 1);
  bytes.set(prefix.slice(0, at + needle.length));
  bytes[at + needle.length] = 0xff;
  bytes.set(prefix.slice(at + needle.length), at + needle.length + 1);
  const native = new Response(bytes);
  assert.match(await native.text(), /before �/);
  const report = await invoke(() => responseFromBytes(bytes, [at + needle.length]).response);
  assert.equal(report.engine.mode, "hybrid-api");
  assert.equal(report.semanticProvider.summary, "before �");
});
test("astral UTF-8 bytes exceed cap while decoded UTF-16 string passes", async () => {
  const raw = envelope("🙂".repeat(70000));
  const bytes = encoder.encode(raw);
  assert.ok(raw.length < LIMIT);
  assert.ok(bytes.byteLength > LIMIT);
  const fixture = responseFromBytes(bytes, [1, bytes.length - 1]);
  const report = await invoke(() => fixture.response);
  assert.equal(report.engine.mode, "hybrid-api");
  // The provider sanitizes accepted summaries to MAX_PROVIDER_TEXT (4000).
  assert.equal(report.semanticProvider.summary.length, 4000);
  assert.ok(report.semanticProvider.summary.startsWith("🙂".repeat(100)));
  assert.equal(fixture.reads(), 3);
});
test("ASCII text above UTF-16 limit fails closed after full native stream consumption", async () => {
  const raw = envelope("x".repeat(LIMIT));
  assert.ok(raw.length > LIMIT);
  const fixture = responseFromBytes(encoder.encode(raw), [1]);
  const report = await invoke(() => fixture.response);
  assert.equal(report.engine.mode, "local");
  assert.equal(report.semanticProvider, null);
  assert.match(report.providerError, /local results preserved/);
  assert.equal(fixture.reads(), 2);
});
test("native Response.text consumes body; synthetic stream-only fixture does not hit text path", async () => {
  const bytes = encoder.encode(envelope("stream transport"));
  const fixture = responseFromBytes(bytes, [3]);
  const native = await invoke(() => fixture.response);
  assert.equal(native.semanticProvider.summary, "stream transport");
  const synthetic = await invoke(() => ({ ok: true, status: 200,
    body: responseFromBytes(bytes, [3]).response.body }));
  assert.equal(synthetic.engine.mode, "local");
  assert.equal(synthetic.semanticProvider, null);
  assert.match(synthetic.providerError, /invalid response or connection failure/);
});
test("native non-OK response error text is sanitized by analyzeGrid fallback", async () => {
  const report = await invoke(() => new Response("SECRET diagnostic", { status: 503 }));
  assert.equal(report.engine.mode, "local");
  assert.ok(!JSON.stringify(report).includes("SECRET"));
  assert.match(report.providerError, /local results preserved/);
});
