import test from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { webcrypto } from "node:crypto";
import { GridWorkspace } from "../web/core.mjs";

globalThis.crypto ??= webcrypto;
const source = readFileSync(new URL("../web/app.mjs", import.meta.url), "utf8");
const bootstrapSource = source.slice(source.indexOf("async function bootstrap() {"), source.indexOf('\nwindow.addEventListener("beforeunload"'));
const persistSource = source.slice(source.indexOf("async function persistWorkspace() {"), source.indexOf("\nasync function persistAndStatus"));
assert.ok(bootstrapSource.startsWith("async function bootstrap() {") && bootstrapSource.includes("await GridWorkspace.importDocument(JSON.parse(stored))"));
assert.ok(persistSource.startsWith("async function persistWorkspace() {"));
const STORAGE_KEY = "dialectic-grid:web-v2:recovery";

function storage(initial = null) {
  const values = new Map();
  if (initial !== null) values.set(STORAGE_KEY, initial);
  const writes = [];
  return {
    values, writes,
    getItem(key) { return values.has(key) ? values.get(key) : null; },
    setItem(key, value) { writes.push([key, value]); values.set(key, value); },
  };
}

async function fixture(seed) {
  const localStorage = storage(seed);
  let workspace;
  let selectedIndex = 7;
  const messages = [];
  const ui = { "#author": { value: "tester" }, "#room-id": { value: "" } };
  const $ = (key) => ui[key] ??= { value: "" };
  const status = (message, kind) => messages.push({ message, kind });
  const factory = new Function("GridWorkspace", "$", "window", "status", "createRoomId", "syncAnalysisProviderControls", "renderAnalysis", "ensureActorId", "renderNetwork", "syncSetupFields", "render", "STORAGE_KEY", "getWorkspace", "setWorkspace", "getSelected", "setSelected",
    "return (async () => { let workspace = getWorkspace(), selectedIndex = getSelected(); " +
    bootstrapSource + "\n" + persistSource +
    "\nawait bootstrap(); setWorkspace(workspace); setSelected(selectedIndex); return async () => { const result = await persistWorkspace(); setWorkspace(workspace); return result; }; })();");
  const persist = await factory(GridWorkspace, $, { localStorage }, status, () => "room", () => {}, () => {}, () => {}, () => {}, () => {}, () => {}, STORAGE_KEY, () => workspace, (v) => workspace = v, () => selectedIndex, (v) => selectedIndex = v);
  return { localStorage, messages, get workspace() { return workspace; }, get selectedIndex() { return selectedIndex; }, persist };
}
async function validDoc() {
  const w = await GridWorkspace.create({ title: "Previously saved", author: "tester", timestamp: "2026-01-01T00:00:00.000Z" });
  await w.editCell(0, { thesis: "Before", antithesis: "", synthesis: "" }, { author: "tester", timestamp: "2026-01-01T00:01:00.000Z" });
  return w.exportDocument();
}
function invalidCase(name, alter) {
  test(name, async () => {
    const doc = await validDoc();
    const seed = alter(JSON.parse(JSON.stringify(doc)));
    const f = await fixture(typeof seed === "string" ? seed : JSON.stringify(seed));
    assert.equal(f.workspace.snapshot().title, "Release Review");
    assert.equal(f.workspace.snapshot().revision, 0);
    assert.equal(f.workspace.provenance().length, 1);
    assert.match(f.messages.at(-1).message, /Local recovery rejected: .*stored copy was left untouched/);
    assert.equal(f.messages.at(-1).kind, "error");
    assert.equal(f.localStorage.writes.length, 0);
    assert.equal(f.localStorage.getItem(STORAGE_KEY), typeof seed === "string" ? seed : JSON.stringify(seed));
    const second = await fixture(f.localStorage.getItem(STORAGE_KEY));
    assert.match(second.messages.at(-1).message, /Local recovery rejected/);
    assert.equal(second.localStorage.writes.length, 0);
    assert.equal(await f.persist(), true);
    const persisted = JSON.parse(f.localStorage.getItem(STORAGE_KEY));
    assert.equal(persisted.grid.title, "Release Review");
    const third = await fixture(f.localStorage.getItem(STORAGE_KEY));
    assert.equal(third.workspace.snapshot().title, "Release Review");
    assert.match(third.messages.at(-1).message, /Verified local recovery restored/);
  });
}
test("absent key creates fresh default without writing and stays fresh on second startup", async () => {
  const f = await fixture();
  assert.equal(f.workspace.snapshot().revision, 0);
  assert.equal(f.localStorage.writes.length, 0);
  assert.match(f.messages.at(-1).message, /^Ready\./);
  const f2 = await fixture();
  assert.equal(f2.localStorage.writes.length, 0);
  assert.equal(f2.workspace.snapshot().title, "Release Review");
});
test("valid document restores persisted revision, chain tip, selection, without writing", async () => {
  const doc = await validDoc();
  const f = await fixture(JSON.stringify(doc));
  assert.equal(f.workspace.snapshot().revision, 1);
  assert.equal(f.workspace.chainTip, doc.chainTip);
  assert.equal(f.selectedIndex, 0);
  assert.match(f.messages.at(-1).message, /Verified local recovery restored/);
  assert.equal(f.localStorage.writes.length, 0);
});
invalidCase("malformed JSON", () => "{broken-json");
invalidCase("valid JSON primitive", () => "null");
invalidCase("unsupported schema", (d) => { d.schema = "dialectic-grid/web-v999"; return d; });
invalidCase("wrong chain tip", (d) => { d.chainTip = "f".repeat(64); return d; });
invalidCase("tampered audit record hash", (d) => { d.provenance[1].hash = "f".repeat(64); d.chainTip = d.provenance[1].hash; return d; });
invalidCase("tampered previous hash", (d) => { d.provenance[1].previousHash = "f".repeat(64); return d; });
invalidCase("revision mismatches replay", (d) => { d.grid.revision = 99; return d; });
invalidCase("grid cell mismatches replay", (d) => { d.grid.cells[0].thesis = "fabricated"; return d; });
invalidCase("missing provenance", (d) => { delete d.provenance; return d; });
invalidCase("extra audit field", (d) => { d.provenance[0].invented = 1; return d; });
