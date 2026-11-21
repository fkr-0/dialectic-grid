import test from "node:test";
import assert from "node:assert/strict";
import { createOpenAICompatibleProvider } from "../../web/analysis.mjs";

const CONTENT = JSON.stringify({ summary: "local oracle", unsupportedClaims: [], fallacies: [], counterarguments: [], evidenceAssessment: [], strengtheningSuggestions: [] });
const WIRE = JSON.stringify({ choices: [{ message: { content: CONTENT } }] });
const BYTES = Buffer.byteLength(WIRE, "utf8");
const endpoint = "https://example.invalid/v1";
const inputs = { snapshot: { cells: [] }, localReport: { cells: [], summary: "", totals: {} } };

// This is an injected text/json transport, not proof of browser wire header validation.
async function probe(header, { body = WIRE, status = 200, jsonOnly = false } = {}) {
  let textCalls = 0;
  let jsonCalls = 0;
  const fetchImpl = async () => ({
    ok: status === 200,
    status,
    headers: new Headers(header === undefined ? {} : { "content-length": header }),
    ...(jsonOnly ? {} : { text: async () => { textCalls++; return body; } }),
    json: async () => { jsonCalls++; return JSON.parse(body); },
  });
  const provider = createOpenAICompatibleProvider({ endpoint, model: "fake", fetchImpl });
  try {
    const result = await provider.analyze(inputs);
    return { accepted: true, result, textCalls, jsonCalls };
  } catch (error) {
    return { accepted: false, message: String(error.message), textCalls, jsonCalls };
  }
}

function parseAdvisoryLength(raw) {
  if (typeof raw !== "string" || !/^(0|[1-9][0-9]*)$/.test(raw)) return null;
  const value = BigInt(raw);
  return value <= BigInt(Number.MAX_SAFE_INTEGER) ? Number(value) : null;
}
function comparePolicy(header, actualBytes) {
  const advisory = parseAdvisoryLength(header);
  return { advisoryAccepts: true, strictAccepts: advisory === null || advisory === actualBytes, parsed: advisory };
}

const cases = [
  ["absent", undefined, null, true],
  ["false", "false", null, true],
  ["fractional", "1.5", null, true],
  ["signed positive", "+1", null, true],
  ["signed negative", "-1", null, true],
  ["huge exponent", "1e1000", null, true],
  ["leading zeros", "0001", null, true],
  ["undersized", String(BYTES - 1), BYTES - 1, false],
  ["oversized", String(BYTES + 1), BYTES + 1, false],
  ["exact", String(BYTES), BYTES, true],
  ["beyond safe integer", "9007199254740993", null, true],
  ["long integer", "9".repeat(500), null, true],
];
for (const [label, header, parsed, strictAccepts] of cases) {
  test("Content-Length " + label + " is ignored by pinned provider", async () => {
    const outcome = await probe(header);
    assert.equal(outcome.accepted, true, JSON.stringify(outcome));
    assert.equal(outcome.result.summary, "local oracle");
    assert.equal(outcome.textCalls, 1);
    assert.equal(outcome.jsonCalls, 0);
    assert.deepEqual(comparePolicy(header, BYTES), { advisoryAccepts: true, strictAccepts, parsed });
  });
}

test("UTF-8 byte length differs from UTF-16 string length", async () => {
  const unicode = WIRE.replace("local oracle", "😀𝄞漢字");
  const actual = Buffer.byteLength(unicode, "utf8");
  assert.ok(actual > unicode.length);
  assert.equal((await probe(String(unicode.length), { body: unicode })).accepted, true);
  assert.equal(comparePolicy(String(unicode.length), actual).strictAccepts, false);
  assert.equal(comparePolicy(String(actual), actual).strictAccepts, true);
});

test("non-OK status rejects before successful-body path, even with exact length", async () => {
  const result = await probe(String(BYTES), { status: 503, body: "service unavailable" });
  assert.equal(result.accepted, false);
  assert.match(result.message, /HTTP 503/);
  assert.equal(result.textCalls, 1);
});

test("JSON-only compatibility ignores Content-Length too", async () => {
  const result = await probe("1", { jsonOnly: true });
  assert.equal(result.accepted, true);
  assert.equal(result.textCalls, 0);
  assert.equal(result.jsonCalls, 1);
});

test("oversize body is bounded only after fully resolved text", async () => {
  const result = await probe("1", { body: "x".repeat(256 * 1024 + 1) });
  assert.equal(result.accepted, false);
  assert.match(result.message, /too large/);
  assert.equal(result.textCalls, 1);
});

test("strict numeric parser is overflow safe and disallows coercion", () => {
  assert.equal(parseAdvisoryLength("9007199254740992"), null);
  assert.equal(parseAdvisoryLength("0"), 0);
  assert.equal(parseAdvisoryLength("01"), null);
  assert.equal(parseAdvisoryLength(" 1"), null);
  assert.equal(parseAdvisoryLength("1.0"), null);
});
