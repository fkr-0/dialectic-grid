import { test } from "node:test";
import assert from "node:assert/strict";
import { createOpenAICompatibleProvider } from "../../web/analysis.mjs";

const snapshot = { title: "Body one-shot", rows: 1, columns: 1, revision: 0, cells: [{ thesis: "A", antithesis: "B", synthesis: "" }] };
const localReport = { summary: "local", totals: {}, cells: [] };
const advisory = { summary: "ok", unsupportedClaims: [], fallacies: [], counterarguments: [], evidenceAssessment: [], strengtheningSuggestions: [] };
const wire = JSON.stringify({ choices: [{ message: { content: JSON.stringify(advisory) } }] });
const provider = (fetchImpl) => createOpenAICompatibleProvider({ endpoint: "https://example.invalid/v1", model: "test", fetchImpl });

for (const [name, factory, expectedCalls, diagnostic] of [
  ["native Response text-only (json masked)", () => { const r = new Response(wire); r.json = undefined; return r; }, ["text"], null],
  ["native Response both accessors", () => new Response(wire), ["text"], null],
  ["native Response consumed before fetch", async () => { const r = new Response(wire); await r.text(); return r; }, ["text"], "Body is unusable"],
  ["native Response locked reader", () => { const r = new Response(wire); r.body.getReader(); return r; }, ["text"], "Body is unusable"],
  ["fake json-only success", () => ({ ok: true, status: 200, json: async () => JSON.parse(wire) }), ["json"], null],
  ["fake both: text success, json throws", () => ({ ok: true, status: 200, text: async () => wire, json: async () => { throw Error("json should not run"); } }), ["text"], null],
  ["fake text throws; json must not fallback", () => ({ ok: true, status: 200, text: async () => { throw Error("text first failure"); }, json: async () => JSON.parse(wire) }), ["text"], "text first failure"],
  ["fake text second call throws", () => { let used = false; return { ok: true, status: 200, text: async () => { if (used) throw Error("double consume"); used = true; return wire; }, json: async () => { throw Error("json fallback"); } }; }, ["text"], null],
  ["fake missing both accessors", () => ({ ok: true, status: 200 }), ["json"], "response.json is not a function"],
  ["error status text diagnostic", () => ({ ok: false, status: 503, text: async () => "synthetic provider secret", json: async () => { throw Error("json should not run"); } }), ["text"], "synthetic provider secret"],
  ["error status text throws and masks", () => ({ ok: false, status: 504, text: async () => { throw Error("private transport detail"); } }), ["text"], "AI endpoint failed with HTTP 504"],
]) {
  test(name, async () => {
    const calls = [];
    const response = await factory();
    for (const method of ["text", "json"]) {
      if (typeof response[method] === "function") {
        const original = response[method].bind(response);
        response[method] = (...args) => { calls.push(method); return original(...args); };
      }
    }
    // Missing json() produces a TypeError from attempting it; record the attempt as a call.
    const wrapped = response instanceof Response ? response : new Proxy(response, { get(target, key, receiver) { if (key === "json" && !("json" in target)) { calls.push("json"); return undefined; } return Reflect.get(target, key, receiver); } });
    let error;
    try { await provider(async () => wrapped).analyze({ snapshot, localReport }); } catch (e) { error = e; }
    assert.deepEqual(calls, expectedCalls);
    if (diagnostic) assert.match(error?.message ?? "", new RegExp(diagnostic));
    else assert.equal(error, undefined);
    if (name.includes("masks")) assert.doesNotMatch(error.message, /private transport detail/);
  });
}
