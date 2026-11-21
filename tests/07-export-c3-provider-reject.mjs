import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import vm from "node:vm";

const revisions = ["25b4265de3afcd0847f22a4fe389b73e6662857a", "7f07e440acdb1cd5dc9b975ec1f69b23424e27e5"];
const outcomes = [];
function extract(source, name) {
  const position = source.indexOf("function " + name + "(");
  const start = source.slice(Math.max(0, position - 6), position) === "async " ? position - 6 : position;
  assert.ok(start >= 0, name + " source absent");
  const brace = source.indexOf("{", start);
  let depth = 0, quote = "", escaped = false;
  for (let i = brace; i < source.length; i++) {
    const c = source[i];
    if (quote) {
      if (escaped) escaped = false;
      else if (c === "\\") escaped = true;
      else if (c === quote) quote = "";
    } else if (c === "'" || c === '"' || c === "`") quote = c;
    else if (c === "{") depth++;
    else if (c === "}" && --depth === 0) return source.slice(start, i + 1);
  }
  throw Error("unterminated " + name);
}
const defer = () => {
  let resolve, reject;
  const promise = new Promise((yes, no) => { resolve = yes; reject = no; });
  return { promise, resolve, reject };
};
async function exercise(rev) {
  const source = execFileSync("git", ["show", rev + ":web/app.mjs"], { encoding: "utf8" });
  const elements = {
    "#run-analysis": { disabled: false },
    "#export-analysis-json": { disabled: true },
    "#export-analysis-markdown": { disabled: true },
    "#author": { value: "tester" },
  };
  const events = [];
  const gate = defer();
  let revision = 1, change = false, analysisReport = null, analysisCalls = 0;
  const workspace = {
    snapshot: () => ({ revision, cells: [{ thesis: "Claim", antithesis: "", synthesis: "" }] }),
    editCell: async () => { if (change) revision++; return change; },
  };
  const sandbox = {
    $: (selector) => elements[selector],
    status: (message, kind = "info") => events.push({ message, kind }),
    analyzeGrid: async () => { analysisCalls++; return gate.promise; },
    analysisProvider: () => ({ analyze() {} }),
    renderAnalysis: () => {
      elements["#export-analysis-json"].disabled = !sandbox.analysisReport;
      elements["#export-analysis-markdown"].disabled = !sandbox.analysisReport;
    },
    editorValues: () => ({ thesis: "Changed", antithesis: "", synthesis: "" }),
    multiplayerActive: () => false,
    persistAndStatus: async (message) => sandbox.status(message + " Local recovery updated.", "good"),
    render: () => {},
    selectedIndex: 0,
    workspace,
    analysisReport,
  };
  const code = ["invalidateAnalysis", "runAnalysis", "saveCell"].map(name => extract(source, name)).join("\n");
  // Preserve the module's lexical report variable via one VM global binding.
  vm.createContext(sandbox);
  vm.runInContext(code.replaceAll("analysisReport", "analysisReport"), sandbox);
  const successful = { engine: { mode: "local" }, summary: "first report", cells: [], semanticProvider: null };
  sandbox.analysisReport = successful;
  sandbox.renderAnalysis();
  assert.equal(elements["#export-analysis-json"].disabled, false);
  assert.equal(elements["#export-analysis-markdown"].disabled, false);

  // Case 1: existing success, pending provider, then reject; prior report survives.
  const running = sandbox.runAnalysis();
  assert.equal(elements["#run-analysis"].disabled, true);
  assert.equal(elements["#export-analysis-json"].disabled, false);
  gate.reject(new Error("provider offline"));
  await running;
  assert.equal(sandbox.analysisReport, successful);
  assert.equal(elements["#run-analysis"].disabled, false);
  assert.equal(events.at(-1).message, "Analysis failed: provider offline");
  assert.equal(events.at(-1).kind, "error");
  outcomes.push({ rev: rev.slice(0, 7), case: "existing-success/provider-reject", status: "PASS", calls: analysisCalls });

  // Case 2: success, pending provider, changed save invalidates, late reject cannot restore report.
  const later = defer();
  sandbox.analyzeGrid = async () => later.promise;
  sandbox.analysisReport = successful;
  sandbox.renderAnalysis();
  const running2 = sandbox.runAnalysis();
  change = true;
  await sandbox.saveCell({ preventDefault() {} });
  assert.equal(revision, 2);
  assert.equal(sandbox.analysisReport, null);
  assert.equal(elements["#export-analysis-json"].disabled, true);
  later.reject(new Error("late rejection"));
  await running2;
  assert.equal(sandbox.analysisReport, null);
  assert.equal(elements["#export-analysis-markdown"].disabled, true);
  outcomes.push({ rev: rev.slice(0, 7), case: "changed-save/late-reject", status: "PASS" });

  // Case 3: button disabled during pending, restored after reject despite save.
  assert.equal(elements["#run-analysis"].disabled, false);
  assert.equal(elements["#export-analysis-json"].disabled, true);
  outcomes.push({ rev: rev.slice(0, 7), case: "button-restoration", status: "PASS" });

  // Case 4: late provider failure overrides successful save status.
  assert.equal(events.at(-2).message, "Cell committed and provenance hash chained. Local recovery updated.");
  assert.equal(events.at(-2).kind, "good");
  assert.equal(events.at(-1).message, "Analysis failed: late rejection");
  assert.equal(events.at(-1).kind, "error");
  outcomes.push({ rev: rev.slice(0, 7), case: "status-precedence/reject-last", status: "PASS" });
}
for (const rev of revisions) await exercise(rev);
for (const row of outcomes) process.stdout.write(JSON.stringify(row) + "\n");
assert.equal(outcomes.length, 8);
