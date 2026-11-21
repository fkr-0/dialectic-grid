// Host-only fake transport; deliberately preserve JSON wire spelling.
import assert from "node:assert/strict";
import { createOpenAICompatibleProvider } from "../../web/analysis.mjs";

const utf8 = (s) => Buffer.byteLength(s, "utf8");
const baseline = { summary: {}, totals: {}, cells: [] };
const wireCases = [
  {
    name: "envelope duplicate lexical key: escaped alias wins",
    wire: String.raw`{"choices":[{"message":{"content":"{\"summary\":\"first\"}"}}],"\u0063hoices":[{"message":{"content":"{\"summary\":\"last\"}"}}]}`,
    expected: { summary: "last" },
    duplicate: true,
  },
  {
    name: "nested assistant duplicate lexical key: escaped alias wins",
    wire: JSON.stringify({ choices: [{ message: { content: String.raw`{"summary":"first","\u0073ummary":"last"}` } }] }),
    expected: { summary: "last" },
    duplicate: true,
  },
  {
    name: "nested assistant reverse key order: ordinary spelling wins",
    wire: JSON.stringify({ choices: [{ message: { content: String.raw`{"\u0073ummary":"first","summary":"last"}` } }] }),
    expected: { summary: "last" },
    duplicate: true,
  },
  {
    name: "Unicode spelling aliases retain different wire byte lengths",
    wire: JSON.stringify({ choices: [{ message: { content: String.raw`{"word":"\u00e9","emoji":"\uD83D\uDE00"}` } }] }),
    expected: { word: "é", emoji: "😀" },
    duplicate: false,
  },
];
let count = 0;
for (const testCase of wireCases) {
  const parsedEnvelope = JSON.parse(testCase.wire);
  const content = parsedEnvelope.choices[0].message.content;
  assert.deepEqual(JSON.parse(content), testCase.expected, testCase.name);
  const observed = [];
  const provider = createOpenAICompatibleProvider({
    endpoint: "https://example.invalid/v1",
    model: "fixture-only",
    fetchImpl: async (_url, request) => {
      assert.equal(request.method, "POST");
      observed.push("text");
      return { ok: true, text: async () => testCase.wire };
    },
  });
  assert.deepEqual(await provider.analyze({ snapshot: {}, localReport: baseline }), testCase.expected);
  assert.deepEqual(observed, ["text"]);
  const bytes = utf8(testCase.wire);
  assert.equal(bytes, new TextEncoder().encode(testCase.wire).length);
  console.log(JSON.stringify({
    name: testCase.name, wireUtf8Bytes: bytes,
    wireUtf16CodeUnits: testCase.wire.length,
    contentUtf8Bytes: utf8(content),
    contentUtf16CodeUnits: content.length,
    duplicate: testCase.duplicate, result: testCase.expected,
  }));
  count++;
}
assert.equal(count, 4);
console.log("PASS 4/4 raw escape/duplicate-key provider fixtures");
