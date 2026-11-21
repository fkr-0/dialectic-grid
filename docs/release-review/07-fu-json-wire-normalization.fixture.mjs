import assert from "node:assert/strict";
import { createOpenAICompatibleProvider } from "../../web/analysis.mjs";

// Fake transports only. Run: node docs/release-review/07-fu-json-wire-normalization.fixture.mjs
const complete = { summary: "OK", unsupportedClaims: [], fallacies: [],
  counterarguments: [], evidenceAssessment: [], strengtheningSuggestions: [] };
const envelope = (summary = "OK") =>
  JSON.stringify({ choices: [{ message: { content: JSON.stringify({ ...complete, summary }) } }] });
const bytes = (value) => Buffer.byteLength(value, "utf8");
const provider = (wire, jsonOnly) => createOpenAICompatibleProvider({
  endpoint: "https://example.invalid/v1", model: "fixture",
  fetchImpl: async () => jsonOnly
    ? { ok: true, json: async () => JSON.parse(wire) }
    : { ok: true, text: async () => wire },
});
async function outcome(wire, jsonOnly) {
  try {
    const value = await provider(wire, jsonOnly).analyze({
      snapshot: { title: "x", rows: 1, columns: 1, revision: 0, cells: [{ thesis: "a", antithesis: "b", synthesis: "" }] },
      localReport: { summary: "local", cells: [], totals: {} },
    });
    return { accepted: true, summary: value.summary };
  } catch (error) { return { accepted: false, error: error.message }; }
}
const cases = [
  ["escaped-unicode", envelope().replace('"choices"', '"\\u0063hoices"')],
  ["whitespace", envelope() + "  \n"],
  ["duplicate-keys", envelope().replace('"choices":', '"duplicate":0,"duplicate":1,"choices":')],
  ["astral", envelope("😀")],
];
for (const [name, wire] of cases) {
  const reconstructed = JSON.stringify(JSON.parse(wire));
  assert.equal(Buffer.compare(Buffer.from(wire), Buffer.from(reconstructed)) === 0,
    name === "astral", name + " byte-fidelity expectation");
  const text = await outcome(wire, false);
  const json = await outcome(wire, true);
  assert.deepEqual(json, text, name + " must preserve semantic result");
  console.log(JSON.stringify({ name, wireBytes: bytes(wire), reconstructedBytes: bytes(reconstructed),
    byteEqual: name === "astral", text, json }));
}
const base = envelope();
for (const boundary of [262144, 262145]) {
  const wire = base + " ".repeat(boundary - bytes(base));
  assert.equal(bytes(wire), boundary);
  const text = await outcome(wire, false);
  const json = await outcome(wire, true);
  assert.equal(text.accepted, boundary === 262144, "ASCII boundary in text path");
  assert.equal(json.accepted, true, "json fallback discards trailing bytes");
  console.log(JSON.stringify({ name: "ascii-boundary-" + boundary, wireBytes: bytes(wire),
    reconstructedBytes: bytes(JSON.stringify(JSON.parse(wire))), text, json }));
}
// Multibyte content can exceed the byte cap while remaining under the UTF-16-unit cap.
const wide = envelope("😀".repeat(70000));
assert.ok(bytes(wide) > 262144 && wide.length < 262144);
const textWide = await outcome(wide, false);
const jsonWide = await outcome(wide, true);
assert.equal(textWide.accepted, true); // UTF-16 units pass despite exceeding byte budget
assert.equal(jsonWide.accepted, true);
console.log(JSON.stringify({ name: "astral-over-byte-cap", wireBytes: bytes(wide),
  utf16Units: wide.length, outerGuardWouldAccept: wide.length <= 262144,
  textAccepted: textWide.accepted, jsonAccepted: jsonWide.accepted }));
