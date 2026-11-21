import assert from "node:assert/strict";
import { Buffer } from "node:buffer";
import { createOpenAICompatibleProvider } from "../../web/analysis.mjs";

const LIMIT = 262144;
const snapshot = { title: "Boundary", rows: 1, columns: 1, revision: 0, cells: [{ thesis: "A", antithesis: "B", synthesis: "C" }] };
const report = { summary: "local", cells: [] };
const utf8 = (value) => Buffer.byteLength(value, "utf8");
const envelope = (message) => ({ choices: [{ message: { content: JSON.stringify({ summary: message }) } }] });
const wire = (message) => JSON.stringify(envelope(message));

async function evaluate(raw, variant) {
  const transport = variant === "text"
    ? async () => ({ ok: true, text: async () => raw })
    : async () => ({ ok: true, json: async () => JSON.parse(raw) });
  const provider = createOpenAICompatibleProvider({ endpoint: "https://fake.invalid", model: "fixture", fetchImpl: transport });
  try {
    await provider.analyze({ snapshot, localReport: report });
    return "accept";
  } catch (error) {
    return "reject:" + error.message;
  }
}

function fitted(character, target, metric) {
  // JSON escaping changes the wire length for lone surrogates; search for the
  // closest payload not exceeding the target rather than assuming one byte/unit.
  let low = 0, high = target;
  while (low < high) {
    const mid = Math.ceil((low + high) / 2);
    if (metric(wire(character.repeat(mid))) <= target) low = mid;
    else high = mid - 1;
  }
  return character.repeat(low);
}

const rows = [];
for (const [name, character] of [["astral", "😀"], ["combining", "e\u0301"], ["lone-surrogate", "\ud800"]]) {
  for (const [boundary, target] of [["at", LIMIT], ["over", LIMIT + 1]]) {
    for (const metric of ["utf16-units", "raw-utf8"]) {
      const measure = metric === "raw-utf8" ? utf8 : (value) => value.length;
      const seed = fitted(character, target, measure);
      const delta = target - measure(wire(seed));
      const payload = wire(seed + "a".repeat(delta));
      assert.equal(measure(payload), target);
      const parsed = JSON.parse(payload);
      const reconstructed = JSON.stringify(parsed);
      const result = {
        character: name, boundary, target, fit: measure === utf8 ? "raw-utf8" : "utf16-units",
        codeUnits: payload.length, rawBytes: utf8(payload), reconstructedBytes: utf8(reconstructed),
        normalizedEqual: reconstructed === payload,
        text: await evaluate(payload, "text"),
        jsonOnly: await evaluate(payload, "json"),
      };
      assert.equal(result.text, result.jsonOnly);
      rows.push(result);
    }
  }
}
// The current provider accepts over-budget UTF-8 envelopes when their UTF-16
// code-unit count is still within its limit.
assert(rows.some((row) => row.rawBytes > LIMIT && row.codeUnits <= LIMIT && row.text === "accept"));
assert(rows.some((row) => row.rawBytes === LIMIT + 1 && row.text.startsWith("reject:")));
process.stdout.write(JSON.stringify({ limit: LIMIT, rows }, null, 2) + "\n");
