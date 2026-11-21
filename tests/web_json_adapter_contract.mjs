import { test } from "node:test";
import assert from "node:assert/strict";
import { analyzeGrid, createOpenAICompatibleProvider } from "../web/analysis.mjs";

const snapshot = Object.freeze({
  title: "JSON adapter contract", rows: 1, columns: 1, revision: 0,
  cells: [{ thesis: "Everyone always agrees.", antithesis: "Evidence is disputed.", synthesis: "" }],
});
const advisory = {
  summary: "Advisory accepted", unsupportedClaims: [], fallacies: [],
  counterarguments: [], evidenceAssessment: [], strengtheningSuggestions: [],
};
const envelope = (content) => ({ choices: [{ message: { content } }] });
const provider = (response) => createOpenAICompatibleProvider({
  endpoint: "https://example.invalid/v1", model: "fixture", apiKey: "fake",
  fetchImpl: async () => ({ ok: true, status: 200, ...response }),
});
const jsonOnly = (value) => provider({ json: async () => value });
const textOnly = (value) => provider({ text: async () => value });
const run = (p) => analyzeGrid(snapshot, { provider: p, now: () => "fixed" });
const fallback = async (p) => {
  const report = await run(p);
  assert.equal(report.engine.mode, "local");
  assert.equal(report.semanticProvider, null);
  assert.match(report.providerError, /local results preserved/);
  assert.ok(report.cells[0].fallacies.length);
  return report;
};

test("JSON-only top-level array, null, and primitive envelopes fail closed", async () => {
  for (const value of [[], null, 0, false, true, "text", 42]) {
    await fallback(jsonOnly(value));
  }
});

test("JSON-only assistant content string and text-part array match HTTP envelope semantics", async () => {
  for (const content of [
    JSON.stringify(advisory),
    [{ type: "text", text: JSON.stringify(advisory) }],
    [{ text: "{\"summary\":" }, { text: JSON.stringify(advisory.summary) + ",\"unsupportedClaims\":[],\"fallacies\":[],\"counterarguments\":[],\"evidenceAssessment\":[],\"strengtheningSuggestions\":[]}" }],
  ]) {
    const payload = envelope(content);
    const a = await run(jsonOnly(payload));
    const b = await run(textOnly(JSON.stringify(payload)));
    assert.equal(a.engine.mode, "hybrid-api");
    assert.deepEqual(a.semanticProvider, b.semanticProvider);
  }
});

test("nested assistant-content object and non-text parts fail closed", async () => {
  for (const content of [
    { text: JSON.stringify(advisory) }, [{ type: "image", image_url: "data:fake" }],
    [{ text: null }], null, 1,
  ]) await fallback(jsonOnly(envelope(content)));
});

test("JSON-only fake nonserializable values cannot be mistaken for HTTP JSON", async () => {
  const cyclic = {}; cyclic.self = cyclic;
  for (const value of [undefined, cyclic, { choices: [1n] }, { choices: [() => 3] }]) {
    await fallback(jsonOnly(value));
  }
  const altered = envelope(JSON.stringify(advisory));
  altered.extra = Symbol("ignored by stringify");
  const report = await run(jsonOnly(altered));
  assert.equal(report.engine.mode, "hybrid-api", "symbol disappears during fake reserialization");
});

test("toJSON hooks mutate fake payload while genuine text never executes a hook", async () => {
  let calls = 0;
  const payload = {
    toJSON() { calls++; return envelope(JSON.stringify(advisory)); },
  };
  const report = await run(jsonOnly(payload));
  assert.equal(calls, 1);
  assert.equal(report.engine.mode, "hybrid-api");
  const wire = await run(textOnly(JSON.stringify(envelope(JSON.stringify(advisory)))));
  assert.equal(wire.engine.mode, "hybrid-api");
  assert.equal(calls, 1);
  const throwing = { toJSON() { throw Error("fixture-secret"); } };
  const rejected = await fallback(jsonOnly(throwing));
  assert.doesNotMatch(JSON.stringify(rejected), /fixture-secret/);
});

test("odd thenables are assimilated by await json() and fail closed where needed", async () => {
  const nested = { then(resolve) { resolve(envelope(JSON.stringify(advisory))); } };
  assert.equal((await run(jsonOnly(nested))).engine.mode, "hybrid-api");
  for (const value of [
    { then(_resolve, reject) { reject(Error("private-thenable")); } },
    { then() { throw Error("private-throw"); } },
  ]) {
    const report = await fallback(jsonOnly(value));
    assert.doesNotMatch(JSON.stringify(report), /private-/);
  }
});

test("when text() and json() both exist, authoritative raw text wins", async () => {
  let jsonCalls = 0;
  const report = await fallback(provider({
    text: async () => "invalid wire",
    json: async () => { jsonCalls++; return envelope(JSON.stringify(advisory)); },
  }));
  assert.equal(jsonCalls, 0);
  assert.equal(report.engine.mode, "local");
});

test("JSON-only fake can shrink oversized logical objects during reserialization", async () => {
  let hookCalls = 0;
  const fake = { toJSON() { hookCalls++; return envelope(JSON.stringify(advisory)); },
    ignored: "x".repeat(300_000) };
  const report = await run(jsonOnly(fake));
  assert.equal(hookCalls, 1);
  assert.equal(report.engine.mode, "hybrid-api");
  await fallback(textOnly(JSON.stringify(envelope("x".repeat(300_000)))));
});
