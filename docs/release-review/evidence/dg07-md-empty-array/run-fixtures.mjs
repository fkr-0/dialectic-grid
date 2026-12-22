import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
const fields = ["unsupportedClaims", "fallacies", "counterarguments", "evidenceAssessment", "strengtheningSuggestions"];
const commits = { baseline: "25b4265de3afcd0847f22a4fe389b73e6662857a", implementation: "7f07e440acdb1cd5dc9b975ec1f69b23424e27e5" };
const modules = {};
for (const [label, commit] of Object.entries(commits)) {
  const source = execFileSync("git", ["show", commit + ":web/analysis.mjs"], { encoding: "utf8" });
  modules[label] = await import("data:text/javascript;base64," + Buffer.from(source).toString("base64"));
}
const objectFor = (field, fixture) => ({ code: field + "-" + fixture, note: "Deterministic object payload for " + field + " in " + fixture, ordinal: fields.indexOf(field) + 1, active: true });
const makePayload = (emptyFields, fixture) => {
  const payload = { summary: "Fixture " + fixture + ": stable semantic summary" };
  for (const field of fields) payload[field] = emptyFields.includes(field) ? [] : [objectFor(field, fixture)];
  return payload;
};
const fixtures = [
  ...fields.map((field) => ({ name: "single-empty-" + field, empty: [field] })),
  { name: "all-five-empty", empty: [...fields] },
  { name: "alternating-empty", empty: [fields[0], fields[2], fields[4]] },
  { name: "two-empty-two-object-rest", empty: [fields[1], fields[3]] },
  { name: "all-five-nonempty-objects", empty: [] },
];
const snapshot = { title: "Empty-array parity fixture", rows: 1, columns: 1, revision: 7, cells: [{ thesis: "A deterministic claim with a traceable source.", antithesis: "", synthesis: "" }] };
const results = [];
for (const fixture of fixtures) {
  const output = {};
  for (const [label, api] of Object.entries(modules)) {
    const payload = makePayload(fixture.empty, fixture.name);
    const report = await api.analyzeGrid(snapshot, { now: () => "2026-11-21T00:00:00.000Z", provider: { analyze: async () => payload } });
    assert.equal(report.engine.mode, "hybrid-api", label + "/" + fixture.name + ": provider mode");
    assert.equal(report.semanticProvider.summary, payload.summary);
    const json = JSON.parse(api.analysisReportToJson(report));
    const markdown = api.analysisReportToMarkdown(report);
    assert.deepEqual(fields.filter((key) => Object.hasOwn(json.semanticProvider, key)), fields);
    for (const key of fields) {
      assert.ok(Array.isArray(json.semanticProvider[key]), label + "/" + fixture.name + ": JSON " + key + " array");
      assert.equal(json.semanticProvider[key].length, fixture.empty.includes(key) ? 0 : 1);
      assert.equal(markdown.includes("### " + key), !fixture.empty.includes(key), label + "/" + fixture.name + ": Markdown heading visibility " + key);
      if (!fixture.empty.includes(key)) assert.ok(markdown.includes(JSON.stringify(json.semanticProvider[key][0])), label + "/" + fixture.name + ": Markdown object serialization " + key);
    }
    output[label] = { json, markdown };
  }
  assert.deepEqual(output.baseline.json.semanticProvider, output.implementation.json.semanticProvider, fixture.name + ": baseline/implementation semantic JSON parity");
  assert.equal(output.baseline.markdown, output.implementation.markdown, fixture.name + ": baseline/implementation Markdown parity");
  const visible = fields.filter((key) => !fixture.empty.includes(key)).length;
  results.push({ fixture: fixture.name, emptyFields: fixture.empty.length, jsonFieldsPreserved: fields.length, markdownArrayHeadingsVisible: visible, markdownArrayHeadingRatio: visible + "/" + fields.length, providerSectionVisible: output.implementation.markdown.includes("## Optional semantic provider"), summaryVisible: output.implementation.markdown.includes(fixture.name) });
}
const totalFieldSlots = results.length * fields.length;
const totalVisible = results.reduce((sum, item) => sum + item.markdownArrayHeadingsVisible, 0);
const allEmpty = results.find((item) => item.fixture === "all-five-empty");
const report = {
  commits, fields, fixtureCount: results.length, minimumRequired: 8, results,
  aggregate: { jsonFieldPresence: "all five fields preserved for every fixture", totalJsonFieldSlots: totalFieldSlots, totalMarkdownArrayHeadingsVisible: totalVisible, aggregateMarkdownHeadingVisibility: totalVisible + "/" + totalFieldSlots, aggregateMarkdownHeadingVisibilityPercent: Number((totalVisible / totalFieldSlots * 100).toFixed(2)), allFiveEmptyFixtureVisibility: allEmpty.markdownArrayHeadingsVisible + "/5" },
  assertions: ["both pinned commits execute in-memory via data: modules", "five array fields are tested empty individually while four are nonempty objects", "all-empty, sparse mixed and all-nonempty object combinations tested", "JSON retains all five array keys including []", "Markdown shows a per-field heading only for nonempty arrays", "nonempty object items are rendered verbatim through JSON.stringify", "baseline and implementation JSON semanticProvider objects match for every fixture", "baseline and implementation Markdown output match byte-for-byte for every fixture"]
};
console.log(JSON.stringify(report, null, 2));