import test from "node:test";
import assert from "node:assert/strict";
import { createOpenAICompatibleProvider, analyzeGrid, analysisReportToJson, analysisReportToMarkdown } from "../web/analysis.mjs";

const snapshot = { title: "Disclosure probe", rows: 1, columns: 1, revision: 1, cells: [{ thesis: "Claim", antithesis: "", synthesis: "" }] };
const localReport = { summary: '', totals: {}, cells: [] };
const make = (response, observed) => createOpenAICompatibleProvider({
  endpoint: "https://fake.invalid/v1", model: "fake", fetchImpl: async () => {
    observed.fetches++;
    return response;
  },
});
const fake = ({ status, body = "", throwing = false, absentText = false, ok = false }, observed) => ({
  ok, ...(status === undefined ? {} : { status }),
  ...(!absentText ? { async text() { observed.texts++; if (throwing) throw Error("read exploded"); return body; } } : {}),
});
async function failure(configuration) {
  const observed = { fetches: 0, texts: 0 };
  const provider = make(fake(configuration, observed), observed);
  const message = await provider.analyze({ snapshot, localReport }).then(() => "SUCCESS", e => e.message);
  return { message, ...observed };
}
test("HTTP 401 JSON secret body is exposed verbatim up to 240 chars", async () => {
  const value = await failure({ status: 401, body: '{"error":{"message":"secret-token-should-not-appear"}}' });
  assert.match(value.message, /secret-token-should-not-appear/);
  assert.match(value.message, /HTTP 401/);
  assert.equal(value.texts, 1);
});
test("missing status coerces to undefined", async () => {
  const value = await failure({ body: "private detail" });
  assert.match(value.message, /HTTP undefined: private detail/);
  assert.equal(value.texts, 1);
});
test("non-numeric status string is emitted as-is", async () => {
  const value = await failure({ status: "token-in-status", body: "opaque" });
  assert.match(value.message, /HTTP token-in-status/);
  assert.equal(value.texts, 1);
});
test("response.text rejection is swallowed, status remains", async () => {
  const value = await failure({ status: 503, throwing: true });
  assert.equal(value.message, "AI endpoint failed with HTTP 503");
  assert.equal(value.texts, 1);
});
test("missing response.text produces status only", async () => {
  const value = await failure({ status: 429, absentText: true });
  assert.equal(value.message, "AI endpoint failed with HTTP 429");
  assert.equal(value.texts, 0);
});
test("null response produces HTTP undefined without body read", async () => {
  const observed = { fetches: 0, texts: 0 };
  const provider = make(null, observed);
  await assert.rejects(provider.analyze({ snapshot, localReport }), /HTTP undefined/);
  assert.equal(observed.texts, 0);
});
test("long response body is truncated but still leaks prefix", async () => {
  const value = await failure({ status: 500, body: "SENSITIVE-" + "x".repeat(2000) });
  assert.match(value.message, /SENSITIVE-/);
  assert.ok(value.message.length < 300);
  assert.equal(value.texts, 1);
});
test("analyzeGrid rejects provider error; successful exports exclude prior failed body's secrets", async () => {
  const observed = { fetches: 0, texts: 0 };
  const provider = make(fake({ status: 403, body: '{"credential":"private-error-secret"}' }, observed), observed);
  await assert.rejects(analyzeGrid(snapshot, { provider }), /private-error-secret/);
  assert.equal(observed.texts, 1);
  const report = await analyzeGrid(snapshot);
  assert.doesNotMatch(analysisReportToJson(report), /private-error-secret|providerError/);
  assert.doesNotMatch(analysisReportToMarkdown(report), /private-error-secret|providerError/);
  assert.equal(report.semanticProvider, null);
});
