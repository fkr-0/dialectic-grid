import test from "node:test";
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { resolve } from "node:path";

const ROOT = resolve(import.meta.dirname, "..");
const BASE = "25b4265de3afcd0847f22a4fe389b73e6662857a";
const CANDIDATE = "7f07e440acdb1cd5dc9b975ec1f69b23424e27e5";
const revisions = [BASE, CANDIDATE];
const cell = (thesis = "") => ({ thesis, antithesis: "", synthesis: "" });
const storage = (initial, fault = "") => {
  let value = initial;
  return {
    getItem() { if (fault === "get") throw Error("SecurityError"); return value ?? null; },
    setItem(_key, next) { if (fault === "set") throw Error("QuotaExceededError"); value = next; },
    value: () => value,
  };
};
async function core(sha) {
  const source = execFileSync("git", ["show", `${sha}:web/core.mjs`], { cwd: ROOT, encoding: "utf8" });
  return import(`data:text/javascript;base64,${Buffer.from(source).toString("base64")}`);
}
function app(sha) {
  return execFileSync("git", ["show", `${sha}:web/app.mjs`], { cwd: ROOT, encoding: "utf8" });
}
async function initial(GridWorkspace) {
  return GridWorkspace.create({ title: "Recovery B", rows: 1, columns: 1, author: "test" });
}
async function persist(workspace, disk) {
  try { disk.setItem("grid", await workspace.exportJson()); return true; }
  catch { return false; }
}
async function reload(GridWorkspace, disk) {
  try {
    const stored = disk.getItem("grid");
    if (stored) return { workspace: await GridWorkspace.importDocument(JSON.parse(stored)), restored: true };
  } catch { /* application bootstrap falls through to default grid */ }
  return { workspace: await initial(GridWorkspace), restored: false };
}
for (const sha of revisions) {
  test(`${sha.slice(0, 7)} app persistence order and error contracts`, () => {
    const source = app(sha);
    assert.match(source, /window\.localStorage\.setItem\(STORAGE_KEY, await workspace\.exportJson\(\)\)/);
    assert.match(source, /catch\s*\{\s*return false;\s*\}/);
    assert.match(source, /if \(changed\)\s*\{\s*invalidateAnalysis\(\);\s*await persistAndStatus/);
    assert.match(source, /const stored = window\.localStorage\.getItem\(STORAGE_KEY\)/);
    assert.match(source, /workspace = await GridWorkspace\.importDocument\(JSON\.parse\(stored\)\)/);
  });
  test(`${sha.slice(0, 7)} missing storage falls back to initial grid`, async () => {
    const { GridWorkspace } = await core(sha);
    const result = await reload(GridWorkspace, storage(null));
    assert.equal(result.restored, false);
    assert.equal(result.workspace.snapshot().revision, 0);
    assert.equal(result.workspace.provenance().length, 1);
  });
  test(`${sha.slice(0, 7)} successful edit with quota throw stays in memory, not disk`, async () => {
    const { GridWorkspace } = await core(sha);
    const memory = await initial(GridWorkspace);
    const disk = storage(null, "set");
    const oldTip = memory.chainTip;
    assert.equal(await memory.editCell(0, cell("new"), { author: "test" }), true);
    assert.equal(await persist(memory, disk), false);
    assert.equal(memory.snapshot().revision, 1);
    assert.equal(memory.provenance().length, 2);
    assert.notEqual(memory.chainTip, oldTip);
    assert.equal(disk.value(), null);
    assert.equal((await reload(GridWorkspace, disk)).workspace.snapshot().revision, 0);
  });
  test(`${sha.slice(0, 7)} older valid disk survives failed overwrite and reload`, async () => {
    const { GridWorkspace } = await core(sha);
    const previous = await initial(GridWorkspace);
    const raw = await previous.exportJson();
    const disk = storage(raw, "set");
    const live = await GridWorkspace.importDocument(JSON.parse(raw));
    await live.editCell(0, cell("not durable"), { author: "test" });
    assert.equal(await persist(live, disk), false);
    const restored = await reload(GridWorkspace, disk);
    assert.equal(restored.restored, true);
    assert.equal(restored.workspace.snapshot().revision, 0);
    assert.equal(restored.workspace.chainTip, previous.chainTip);
    assert.notEqual(live.chainTip, restored.workspace.chainTip);
    assert.equal(disk.value(), raw);
  });
  test(`${sha.slice(0, 7)} storage getter throw loses recovery but not live edit`, async () => {
    const { GridWorkspace } = await core(sha);
    const disk = storage(null, "get");
    const live = await initial(GridWorkspace);
    await live.editCell(0, cell("live"), { author: "test" });
    const reloaded = await reload(GridWorkspace, disk);
    assert.equal(reloaded.restored, false);
    assert.equal(live.snapshot().revision, 1);
    assert.equal(reloaded.workspace.snapshot().revision, 0);
  });
  test(`${sha.slice(0, 7)} new grid and quota failure leave old disk grid`, async () => {
    const { GridWorkspace } = await core(sha);
    const old = await initial(GridWorkspace);
    const disk = storage(await old.exportJson(), "set");
    const newer = await GridWorkspace.create({ title: "Replacement", rows: 2, columns: 1, author: "test" });
    assert.equal(await persist(newer, disk), false);
    assert.equal(newer.snapshot().revision, 0);
    assert.equal(newer.provenance().length, 1);
    assert.equal((await reload(GridWorkspace, disk)).workspace.snapshot().title, "Recovery B");
  });
  test(`${sha.slice(0, 7)} no-op does not increment revision, chain or provenance`, async () => {
    const { GridWorkspace } = await core(sha);
    const live = await initial(GridWorkspace);
    const tip = live.chainTip;
    assert.equal(await live.editCell(0, cell(), { author: "test" }), false);
    assert.equal(live.snapshot().revision, 0);
    assert.equal(live.chainTip, tip);
    assert.equal(live.provenance().length, 1);
  });
  test(`${sha.slice(0, 7)} successful persistence restores matching revision and tip`, async () => {
    const { GridWorkspace } = await core(sha);
    const live = await initial(GridWorkspace);
    await live.editCell(0, cell("durable"), { author: "test" });
    const disk = storage(null);
    assert.equal(await persist(live, disk), true);
    const reloaded = await reload(GridWorkspace, disk);
    assert.equal(reloaded.restored, true);
    assert.deepEqual(reloaded.workspace.snapshot(), live.snapshot());
    assert.equal(reloaded.workspace.chainTip, live.chainTip);
    assert.equal(reloaded.workspace.provenance().length, 2);
  });
}
