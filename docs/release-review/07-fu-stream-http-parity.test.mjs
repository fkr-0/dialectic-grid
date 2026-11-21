import { test } from "node:test";
import assert from "node:assert/strict";
import { analyzeGrid, createOpenAICompatibleProvider } from "../../web/analysis.mjs";

const snapshot = { title: "HTTP parity", rows: 1, columns: 1, revision: 0,
  cells: [{ thesis: "A", antithesis: "B", synthesis: "" }] };
const advisory = { summary: "remote advisory", unsupportedClaims: [], fallacies: [],
  counterarguments: [], evidenceAssessment: [], strengtheningSuggestions: [] };
const wire = JSON.stringify({ choices: [{ message: { content: JSON.stringify(advisory) } }] });
const bytes = new TextEncoder().encode(wire);
const CAP = 256 * 1024;

function response(kind, status, body, contentLength) {
  const streamBody = new ReadableStream({ start(c) { if (body.length) c.enqueue(body); c.close(); } });
  const result = { ok: status === 200, status,
    headers: new Headers(contentLength === undefined ? {} : { "content-length": String(contentLength) }),
    body: streamBody };
  if (kind === "text") result.text = async () => new TextDecoder().decode(body);
  if (kind === "json") result.json = async () => JSON.parse(new TextDecoder().decode(body));
  return result;
}
async function run(kind, status, body, contentLength) {
  const provider = createOpenAICompatibleProvider({ endpoint: "https://example.invalid",
    model: "fixture", timeoutMs: 100, fetchImpl: async () => response(kind, status, body, contentLength) });
  return analyzeGrid(snapshot, { provider });
}
const checkLocal = (r) => {
  assert.equal(r.engine.mode, "local");
  assert.equal(r.semanticProvider, null);
  assert.match(r.providerError, /local results preserved/);
  assert.ok(r.providerError.length < 160);
};
test("200 text/json compatibility differs from stream-only transport", async () => {
  for (const kind of ["text", "json"]) {
    const r = await run(kind, 200, bytes);
    assert.equal(r.engine.mode, "hybrid-api", kind);
  }
  checkLocal(await run("stream", 200, bytes));
});
test("400/503 diagnostics are sanitized, but non-OK text reads are unbounded", async () => {
  for (const status of [400, 503]) {
    for (const kind of ["text", "json", "stream"]) {
      const body = new TextEncoder().encode("secret diagnostic " + "x".repeat(CAP + 1));
      const r = await run(kind, status, body, "1");
      checkLocal(r);
      assert.doesNotMatch(JSON.stringify(r), /secret diagnostic/);
      assert.doesNotMatch(r.providerError, new RegExp("HTTP " + status)); // public diagnostic deliberately hides status
    }
  }
});
test("Content-Length is ignored for missing/false/undersized/oversized values", async () => {
  for (const header of [undefined, "false", "1", String(CAP + 4096)]) {
    assert.equal((await run("text", 200, bytes, header)).engine.mode, "hybrid-api");
    assert.equal((await run("json", 200, bytes, header)).engine.mode, "hybrid-api");
    checkLocal(await run("stream", 200, bytes, header));
  }
});
test("empty, malformed JSON and invalid UTF-8 characterize mode-specific gaps", async () => {
  const cases = [new Uint8Array(), new TextEncoder().encode("{bad"), Uint8Array.from([0xff])];
  for (const data of cases) {
    for (const kind of ["text", "json", "stream"]) checkLocal(await run(kind, 200, data));
  }
  // text() substitutes U+FFFD whereas json() rejects decoding-independent malformed JSON;
  // neither exposes a byte-authenticity guarantee.
  const replacement = new Uint8Array([...bytes, 0xff]);
  checkLocal(await run("text", 200, replacement));
});
