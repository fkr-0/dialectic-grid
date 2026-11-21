import { test } from "node:test";
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import * as baseline from "../../web/analysis.mjs";

const candidateSource = execFileSync("git", ["show", "7f07e44:web/analysis.mjs"], { encoding: "utf8" });
const candidate = await import("data:text/javascript;base64," + Buffer.from(candidateSource).toString("base64"));
const snapshot = { title: "Transport contract", rows: 1, columns: 1, revision: 0,
  cells: [{ thesis: "Everyone knows this is perfect.", antithesis: "Evidence is needed.", synthesis: "" }] };
const advisory = { summary: "Semantic advisory", unsupportedClaims: [], fallacies: [],
  counterarguments: [], evidenceAssessment: [], strengtheningSuggestions: [] };
const envelope = (content) => ({ choices: [{ message: { content } }] });
const good = envelope(JSON.stringify(advisory));
const cases = [
  ["both text and json valid", () => ({ ok: true, text: async () => JSON.stringify(good), json: async () => good }), true, true],
  ["json only", () => ({ ok: true, json: async () => good }), true, true],
  ["text only", () => ({ ok: true, text: async () => JSON.stringify(good) }), false, true],
  ["neither capability", () => ({ ok: true }), false, false],
  ["text nonstring", () => ({ ok: true, text: async () => ({ bogus: 1 }), json: async () => good }), true, false],
  ["json throwing", () => ({ ok: true, json: async () => { throw new Error("secret-json"); } }), false, false],
  ["null response", () => null, false, false],
  ["choices empty", () => ({ ok: true, json: async () => ({ choices: [] }), text: async () => JSON.stringify({ choices: [] }) }), false, false],
  ["choices not array", () => ({ ok: true, json: async () => ({ choices: {} }), text: async () => JSON.stringify({ choices: {} }) }), false, false],
  ["message absent", () => ({ ok: true, json: async () => ({ choices: [{}] }), text: async () => JSON.stringify({ choices: [{}] }) }), false, false],
  ["mixed parts with valid JSON text", () => ({ ok: true, json: async () => envelope([{ type: "text", text: JSON.stringify(advisory) }, { type: "image_url", image_url: "ignored" }]), text: async () => JSON.stringify(envelope([{ type: "text", text: JSON.stringify(advisory) }, { type: "image_url", image_url: "ignored" }])) }), true, true],
  ["parts all nontext", () => ({ ok: true, json: async () => envelope([{ type: "image_url", image_url: "ignored" }]), text: async () => JSON.stringify(envelope([{ type: "image_url", image_url: "ignored" }])) }), false, false],
  ["text throws with json present", () => ({ ok: true, text: async () => { throw new Error("secret-text"); }, json: async () => good }), true, false],
];
for (const [name, fetchImpl, baselineHybrid, candidateHybrid] of cases) {
  test(name, async () => {
    for (const [revision, impl, expectedHybrid] of [
      ["baseline", baseline, baselineHybrid], ["candidate", candidate, candidateHybrid],
    ]) {
      const provider = impl.createOpenAICompatibleProvider({
        endpoint: "https://example.invalid/v1", model: "fixture",
        fetchImpl: async () => fetchImpl(),
      });
      let report;
      try { report = await impl.analyzeGrid(snapshot, { provider, now: () => "fixed" }); }
      catch (error) {
        assert.equal(revision, "baseline");
        assert.equal(expectedHybrid, false);
        assert.ok(error instanceof Error);
        continue;
      }
      assert.equal(report.engine.mode === "hybrid-api", expectedHybrid, revision + " " + name);
      if (!expectedHybrid) {
        assert.equal(report.semanticProvider, null);
        assert.deepEqual(report.cells, (await impl.analyzeGrid(snapshot)).cells);
        assert.doesNotMatch(JSON.stringify(report), /secret-(text|json)/);
      } else {
        assert.equal(report.semanticProvider.summary, advisory.summary);
      }
    }
  });
}
