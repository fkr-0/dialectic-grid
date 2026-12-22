import test from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { webcrypto } from "node:crypto";
import { GridWorkspace } from "../web/core.mjs";

globalThis.crypto ??= webcrypto;
const source = readFileSync(new URL("../web/app.mjs", import.meta.url), "utf8");
const begin = source.indexOf("async function bootstrap() {");
const end = source.indexOf("\nwindow.addEventListener(\"beforeunload\"", begin);
assert.ok(begin >= 0 && end > begin, "source bootstrap boundaries must remain identifiable");
const bootstrapSource = source.slice(begin, end);
assert.match(bootstrapSource, /GridWorkspace\.importDocument\(JSON\.parse\(stored\)\)/);
assert.match(bootstrapSource, /Local recovery rejected:/);

const fixedTime = "2026-11-21T00:00:00.000Z";
const valid = await GridWorkspace.create({ title: "Proof", rows: 1, columns: 1, author: "tester", timestamp: fixedTime });
await valid.editCell(0, { thesis: "A", antithesis: "", synthesis: "" }, { author: "tester", timestamp: fixedTime });
const original = await valid.exportDocument();
const copy = () => JSON.parse(JSON.stringify(original));
const payload = (mutate) => { const d = copy(); mutate(d); return JSON.stringify(d); };

async function execute(stored) {
  const calls = { reads: 0, writes: 0, statuses: [], render: 0 };
  const storage = {
    getItem(key) { assert.equal(key, "dialectic-grid:web-v2:recovery"); calls.reads++; return stored; },
    setItem() { calls.writes++; },
    removeItem() { calls.writes++; },
  };
  const window = { localStorage: storage };
  const nodes = { "#author": { value: "tester" }, "#room-id": { value: "" } };
  const $ = (selector) => nodes[selector] ?? (nodes[selector] = {});
  const status = (message, level) => calls.statuses.push({ message, level });
  const render = () => { calls.render++; };
  const noOp = () => {};
  const run = new Function("GridWorkspace", "window", "$", "status", "render",
    "syncAnalysisProviderControls", "renderAnalysis", "ensureActorId", "createRoomId", "renderNetwork",
    "syncSetupFields", "MAX_GRID_SIDE",
    `return (async () => { let workspace = null; let selectedIndex = -1; const STORAGE_KEY = "dialectic-grid:web-v2:recovery"; ${bootstrapSource}; await bootstrap(); return { workspace, selectedIndex }; })();`);
  const result = await run(GridWorkspace, window, $, status, render, noOp, noOp, noOp, () => "r", noOp, noOp, 24);
  return { ...result, calls };
}

async function rejected(name, json, pattern) {
  await test(name, async () => {
    const { workspace, calls } = await execute(json);
    assert.equal(calls.reads, 1);
    assert.equal(calls.writes, 0, "bootstrap must not rewrite or erase rejected storage");
    assert.equal(calls.render, 1);
    assert.equal(calls.statuses.at(-1).level, "error");
    assert.match(calls.statuses.at(-1).message, /stored copy was left untouched/);
    assert.match(calls.statuses.at(-1).message, pattern);
    assert.equal(workspace.snapshot().title, "Release Review");
    assert.equal(workspace.snapshot().revision, 0);
  });
}

await test("valid stored state recovers without writes", async () => {
  const { workspace, calls, selectedIndex } = await execute(JSON.stringify(original));
  assert.equal(calls.writes, 0);
  assert.equal(calls.statuses.at(-1).level, "good");
  assert.equal(selectedIndex, 0);
  assert.deepEqual(workspace.snapshot(), original.grid);
});
await rejected("duplicate audit sequence", payload(d => { d.provenance[1].sequence = 1; }), /sequence/);
await rejected("string sequence", payload(d => { d.provenance[1].sequence = "2"; }), /sequence/);
await rejected("nonarray provenance", payload(d => { d.provenance = { 0: d.provenance[0] }; }), /provenance must be an array/);
await rejected("null audit record", payload(d => { d.provenance[0] = null; }), /audit record 1 is invalid/);
await rejected("prototype-shaped own key on record", payload(d => { Object.defineProperty(d.provenance[0], "__proto__", { value: "poison", enumerable: true, configurable: true }); }), /fields are invalid/);
await rejected("explicit constructor own key", payload(d => { d.provenance[0].constructor = "poison"; }), /fields are invalid/);
await rejected("nested audit change mutation", payload(d => { d.provenance[1].change.after.thesis = "tampered"; }), /hash mismatch/);
await rejected("NaN-like grid revision string", payload(d => { d.grid.revision = "NaN"; }), /grid revision is invalid/);
await rejected("noninteger 1e309 dimension parsed as Infinity", '{"schema":"dialectic-grid/web-v2","grid":{"title":"X","rows":1e309,"columns":1,"revision":0,"cells":[]},"provenance":[],"chainTip":""}', /document fields are invalid/);
await rejected("replay mismatch despite intact hash chain", payload(d => { d.grid.cells[0].thesis = "changed"; }), /does not match immutable provenance replay/);
await rejected("chain tip mismatch", payload(d => { d.chainTip = "0".repeat(64); }), /chain tip/);
await rejected("invalid change type with unchanged hash", payload(d => { d.provenance[0].change = []; }), /hash mismatch|audit/);
