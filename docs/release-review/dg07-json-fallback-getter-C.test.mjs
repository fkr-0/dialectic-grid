import assert from "node:assert/strict";
import { test } from "node:test";
import { analyzeGrid, createOpenAICompatibleProvider } from "../../web/analysis.mjs";

const snapshot = { title: "Getter boundary", rows: 1, columns: 1, revision: 0,
  cells: [{ thesis: "Everyone knows this.", antithesis: "Test it.", synthesis: "" }] };
const valid = { summary: "advisory", unsupportedClaims: [], fallacies: [],
  counterarguments: [], evidenceAssessment: [], strengtheningSuggestions: [] };
const envelope = (content) => ({ choices: [{ message: { content } }] });
const provider = (response) => createOpenAICompatibleProvider({
  endpoint: "https://example.invalid/v1", model: "fixture",
  fetchImpl: async () => response,
});
async function verify(response, accepted) {
  Object.defineProperties(response, { ok: { value: true }, status: { value: 200 } });
  const local = await analyzeGrid(snapshot, { now: () => "fixed" });
  const result = await analyzeGrid(snapshot, { provider: provider(response), now: () => "fixed" });
  assert.deepEqual(result.cells, local.cells);
  assert.deepEqual(result.totals, local.totals);
  assert.equal(result.summary, local.summary);
  assert.equal(result.grid.revision, local.grid.revision);
  assert.equal(result.engine.mode, accepted ? "hybrid-api" : "local");
  if (accepted) {
    assert.equal(result.semanticProvider.summary, "advisory");
    assert.equal(result.providerError, undefined);
  } else {
    assert.equal(result.semanticProvider, null);
    assert.match(result.providerError, /local results preserved/);
  }
}
test("json-only transport accepts valid envelope and preserves baseline", async () => {
  await verify({ json: async () => envelope(JSON.stringify(valid)) }, true);
});
test("missing text and missing json reject", async () => {
  await verify({}, false);
});
test("non-callable text getter falls back to json", async () => {
  await verify({ text: undefined, json: async () => envelope(JSON.stringify(valid)) }, true);
  await verify({ text: null, json: async () => envelope(JSON.stringify(valid)) }, true);
});
test("throwing and rejecting text do not consult json fallback", async () => {
  for (const text of [() => { throw Error("secret"); }, async () => { throw Error("secret"); }]) {
    let jsonCalls = 0;
    await verify({ text, json: async () => { jsonCalls++; return envelope(JSON.stringify(valid)); } }, false);
    assert.equal(jsonCalls, 0);
  }
});
test("getter access throwing also preserves baseline", async () => {
  const response = { json: async () => envelope(JSON.stringify(valid)) };
  Object.defineProperty(response, "text", { get() { throw Error("secret"); } });
  await verify(response, false);
});
test("malformed JSON-only envelopes fail closed", async () => {
  for (const payload of [
    null, [], {}, { choices: [] }, { choices: [{ message: {} }] },
    envelope("broken"), envelope(JSON.stringify({ summary: "incomplete" })),
    envelope(JSON.stringify({ ...valid, fallacies: null })),
    envelope(JSON.stringify({ ...valid, summary: { nested: true } })),
    { choices: [{ message: { content: { nested: valid } } }] },
  ]) await verify({ json: async () => payload }, false);
});
test("nested content text-part array is intentionally accepted", async () => {
  await verify({ json: async () => envelope([{ text: JSON.stringify(valid) }]) }, true);
});
test("text source always takes precedence over json-only alternate", async () => {
  let jsonCalls = 0;
  await verify({
    text: async () => JSON.stringify(envelope(JSON.stringify(valid))),
    json: async () => { jsonCalls++; throw Error("unused"); },
  }, true);
  assert.equal(jsonCalls, 0);
});
