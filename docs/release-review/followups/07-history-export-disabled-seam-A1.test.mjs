// Host-only, source-extracted test: no app, browser, or network.
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import vm from "node:vm";

const src = readFileSync(new URL("../../../web/app.mjs", import.meta.url), "utf8");
const functionNames = ["renderAnalysis", "runAnalysis", "exportAnalysisJson", "exportAnalysisMarkdown"];
const getFunction = (name) => {
  const found = src.indexOf(`function ${name}(`);
  const start = name === "runAnalysis" ? found - "async ".length : found;
  assert.ok(start >= 0, name);
  const opening = src.indexOf("{", start);
  let depth = 0;
  for (let i = opening; i < src.length; i++) {
    if (src[i] === "{") depth++;
    if (src[i] === "}" && --depth === 0) return src.slice(start, i + 1);
    // The four source functions have no curly braces inside string literals
    // affecting this balanced-brace extraction.
  }
  throw new Error(`unclosed ${name}`);
};
// Extracting these exact functions ensures that mocks cannot replace the app logic.
const extracted = functionNames.map(getFunction).join("\n");
const deferred = () => {
  let resolve, reject;
  const promise = new Promise((a, b) => { resolve = a; reject = b; });
  return { promise, resolve, reject };
};
let passed = 0;
async function check(name, fn) {
  await fn();
  passed++;
  process.stdout.write(`PASS ${name}\n`);
}
function harness(initial = null) {
  const nodes = new Map();
  const el = (id) => {
    if (!nodes.has(id)) nodes.set(id, { disabled: id.startsWith("export-analysis"), textContent: "", replaceChildren() {}, append() {} });
    return nodes.get(id);
  };
  const calls = [], downloads = [], statuses = [];
  const ctx = vm.createContext({
    $: (id) => el(id), document: { createElement: () => ({ append() {}, className: "", textContent: "" }) },
    workspace: { snapshot: () => ({ revision: "snap" }) },
    analysisProvider: () => null,
    analyzeGrid: () => { throw Error("set analyzeGrid first"); },
    analysisReportToJson: (r) => JSON.stringify({ id: r.id }),
    analysisReportToMarkdown: (r) => `md:${r.id}`,
    download: (...xs) => downloads.push(xs),
    status: (...xs) => statuses.push(xs),
  });
  vm.runInContext(`let analysisReport = null; ${extracted}`, ctx);
  function setReport(r) { ctx.__incoming = r; vm.runInContext("analysisReport = __incoming; renderAnalysis()", ctx); }
  function report() { return vm.runInContext("analysisReport", ctx); }
  const run = () => vm.runInContext("runAnalysis()", ctx);
  const exportBoth = () => vm.runInContext("exportAnalysisJson(); exportAnalysisMarkdown()", ctx);
  if (initial) setReport(initial);
  else vm.runInContext("renderAnalysis()", ctx);
  return { ctx, el, run, exportBoth, setReport, report, calls, downloads, statuses };
}
const report = (id) => ({ id, summary: id, cells: [], engine: { mode: "local" }, semanticProvider: null });

await check("01 no sink -> both buttons disabled", () => {
  const h = harness();
  assert.equal(h.el("#export-analysis-json").disabled, true);
  assert.equal(h.el("#export-analysis-markdown").disabled, true);
});
await check("02 no sink -> both direct handlers no-op", () => {
  const h = harness(); h.exportBoth(); assert.equal(h.downloads.length, 0);
});
await check("03 old sink -> both buttons enabled and handlers export old", () => {
  const h = harness(report("old")); h.exportBoth();
  assert.equal(h.el("#export-analysis-json").disabled, false);
  assert.equal(h.el("#export-analysis-markdown").disabled, false);
  assert.deepEqual(h.downloads.map((x) => x[1]), ['{"id":"old"}', "md:old"]);
});
await check("04 no sink + first pending -> disabled, direct no-op", async () => {
  const h = harness(), d = deferred(); h.ctx.analyzeGrid = () => d.promise;
  const pending = h.run(); h.exportBoth();
  assert.equal(h.el("#run-analysis").disabled, true);
  assert.equal(h.el("#export-analysis-json").disabled, true);
  assert.equal(h.downloads.length, 0);
  d.resolve(report("new")); await pending;
});
await check("05 previous sink + new pending -> enabled, direct old exports", async () => {
  const h = harness(report("old")), d = deferred(); h.ctx.analyzeGrid = () => d.promise;
  const pending = h.run(); h.exportBoth();
  assert.equal(h.el("#export-analysis-json").disabled, false);
  assert.equal(h.el("#export-analysis-markdown").disabled, false);
  assert.equal(h.downloads[0][1], '{"id":"old"}');
  d.resolve(report("new")); await pending;
});
await check("06 first pending resolution -> new sink enabled and exported", async () => {
  const h = harness(), d = deferred(); h.ctx.analyzeGrid = () => d.promise;
  const pending = h.run(); d.resolve(report("new")); await pending; h.exportBoth();
  assert.equal(h.el("#export-analysis-json").disabled, false);
  assert.equal(h.downloads[0][1], '{"id":"new"}');
});
await check("07 newer resolves first, older last -> old overwrite", async () => {
  const h = harness(), a = deferred(), b = deferred(); let i = 0;
  h.ctx.analyzeGrid = () => (++i === 1 ? a.promise : b.promise);
  const p1 = h.run(), p2 = h.run(); b.resolve(report("new")); await p2;
  h.exportBoth(); assert.equal(h.downloads[0][1], '{"id":"new"}');
  a.resolve(report("old")); await p1; h.exportBoth();
  assert.equal(h.downloads[2][1], '{"id":"old"}');
});
await check("08 older resolves first, newer last -> new final sink", async () => {
  const h = harness(), a = deferred(), b = deferred(); let i = 0;
  h.ctx.analyzeGrid = () => (++i === 1 ? a.promise : b.promise);
  const p1 = h.run(), p2 = h.run(); a.resolve(report("old")); await p1;
  assert.equal(h.el("#run-analysis").disabled, false);
  h.exportBoth(); assert.equal(h.downloads[0][1], '{"id":"old"}');
  b.resolve(report("new")); await p2; h.exportBoth();
  assert.equal(h.downloads[2][1], '{"id":"new"}');
});
await check("09 rejection with old sink -> retained and enabled", async () => {
  const h = harness(report("old")), d = deferred(); h.ctx.analyzeGrid = () => d.promise;
  const pending = h.run(); d.reject(Error("provider failure")); await pending; h.exportBoth();
  assert.equal(h.el("#export-analysis-json").disabled, false);
  assert.equal(h.downloads[0][1], '{"id":"old"}');
});
await check("10 invalidated pending sink -> disabled despite running", async () => {
  const h = harness(report("old")), d = deferred(); h.ctx.analyzeGrid = () => d.promise;
  const pending = h.run(); h.setReport(null); h.exportBoth();
  assert.equal(h.el("#export-analysis-json").disabled, true);
  assert.equal(h.downloads.length, 0);
  d.resolve(report("late")); await pending;
});
await check("11 disabled DOM flag alone does not guard direct export", () => {
  const h = harness(report("old")); h.el("#export-analysis-json").disabled = true;
  h.el("#export-analysis-markdown").disabled = true; h.exportBoth();
  assert.equal(h.downloads.length, 2);
});
process.stdout.write(`RESULT ${passed} source-extracted cases passed\n`);
