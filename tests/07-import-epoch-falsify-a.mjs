import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { execFileSync } from "node:child_process";
import vm from "node:vm";
import test from "node:test";

const BASE = "25b4265de3afcd0847f22a4fe389b73e6662857a";
const CANDIDATE = "7f07e440acdb1cd5dc9b975ec1f69b23424e27e5";
function deferred() {
  let resolve, reject;
  const promise = new Promise((yes, no) => { resolve = yes; reject = no; });
  return { promise, resolve, reject };
}
function sourceAt(revision) {
  return execFileSync("git", ["show", `${revision}:web/app.mjs`], { encoding: "utf8" });
}
function makeHarness(revision) {
  const source = sourceAt(revision);
  const start = source.indexOf("async function importGrid(file) {");
  const end = source.indexOf("\n$(\"#create-form\")", start);
  assert.ok(start >= 0 && end > start);
  const extracted = source.slice(start, end);
  const events = [];
  const input = { value: "picked" };
  const old = { tag: "initial", revision: 0 };
  const ctx = {
    workspace: old, selectedIndex: 9, importInput: input,
    multiplayerActive: () => false,
    status: (msg, kind) => events.push(["status", msg, kind]),
    syncSetupFields: () => events.push(["sync"]),
    render: () => events.push(["render"]),
    invalidateAnalysis: () => events.push(["invalidate"]),
    persistAndStatus: async (msg) => { events.push(["persist", ctx.workspace.tag, msg]); },
    GridWorkspace: { importDocument: async (doc) => { events.push(["validate", doc.tag]); return { tag: doc.tag, revision: 0 }; } },
  };
  vm.createContext(ctx);
  vm.runInContext(extracted + "\nthis.importGrid = importGrid;", ctx);
  const file = (tag, gate = deferred()) => ({ file: { text: () => gate.promise }, gate, tag });
  const launch = (item) => ctx.importGrid(item.file);
  return { ctx, events, input, old, file, launch };
}
for (const revision of [BASE, CANDIDATE]) {
  test(`${revision.slice(0, 7)} older file.text completes after newer: older import wins`, async () => {
    const h = makeHarness(revision), a = h.file("old"), b = h.file("new");
    const pa = h.launch(a), pb = h.launch(b);
    b.gate.resolve('{"tag":"new"}'); await pb;
    a.gate.resolve('{"tag":"old"}'); await pa;
    assert.equal(h.ctx.workspace.tag, "old");
    assert.deepEqual(h.events.filter(e => e[0] === "persist").map(e => e[1]), ["new", "old"]);
  });
  test(`${revision.slice(0, 7)} earlier import completes first: later import wins`, async () => {
    const h = makeHarness(revision), a = h.file(), b = h.file();
    const pa = h.launch(a), pb = h.launch(b);
    a.gate.resolve('{"tag":"old"}'); await pa;
    b.gate.resolve('{"tag":"new"}'); await pb;
    assert.equal(h.ctx.workspace.tag, "new");
  });
  test(`${revision.slice(0, 7)} user edit while file.text pending is overwritten`, async () => {
    const h = makeHarness(revision), a = h.file();
    const pa = h.launch(a);
    h.ctx.workspace = { tag: "edited", revision: 1 };
    a.gate.resolve('{"tag":"imported"}'); await pa;
    assert.equal(h.ctx.workspace.tag, "imported");
    assert.equal(h.ctx.selectedIndex, 0);
  });
  test(`${revision.slice(0, 7)} malformed late import leaves newer state but changes status`, async () => {
    const h = makeHarness(revision), a = h.file(), b = h.file();
    const pa = h.launch(a), pb = h.launch(b);
    b.gate.resolve('{"tag":"new"}'); await pb;
    a.gate.resolve("{bad"); await pa;
    assert.equal(h.ctx.workspace.tag, "new");
    assert.match(h.events.at(-1)[1], /Import rejected:/);
    assert.equal(h.input.value, "");
  });
  test(`${revision.slice(0, 7)} delayed validation can reverse even ordered reads`, async () => {
    const h = makeHarness(revision), slow = deferred();
    h.ctx.GridWorkspace.importDocument = async doc => doc.tag === "old" ? slow.promise : { tag: doc.tag };
    const a = h.file(), b = h.file();
    const pa = h.launch(a), pb = h.launch(b);
    a.gate.resolve('{"tag":"old"}');
    await Promise.resolve(); await Promise.resolve();
    b.gate.resolve('{"tag":"new"}'); await pb;
    slow.resolve({ tag: "old" }); await pa;
    assert.equal(h.ctx.workspace.tag, "old");
  });
  test(`${revision.slice(0, 7)} intervening edit between two imports is lost to stale completion`, async () => {
    const h = makeHarness(revision), a = h.file(), b = h.file();
    const pa = h.launch(a), pb = h.launch(b);
    b.gate.resolve('{"tag":"new"}'); await pb;
    h.ctx.workspace = { tag: "user-edit", revision: 5 };
    a.gate.resolve('{"tag":"old"}'); await pa;
    assert.equal(h.ctx.workspace.tag, "old");
  });
  test(`${revision.slice(0, 7)} stale completion resets selection and invokes invalidation`, async () => {
    const h = makeHarness(revision), a = h.file(), b = h.file();
    const pa = h.launch(a), pb = h.launch(b);
    b.gate.resolve('{"tag":"new"}'); await pb;
    h.ctx.selectedIndex = 4;
    a.gate.resolve('{"tag":"old"}'); await pa;
    assert.equal(h.ctx.selectedIndex, 0);
    assert.equal(h.events.filter(e => e[0] === "invalidate").length, 2);
  });
  test(`${revision.slice(0, 7)} file.text rejection does not commit`, async () => {
    const h = makeHarness(revision), a = h.file();
    const pa = h.launch(a);
    a.gate.reject(new Error("read failed")); await pa;
    assert.equal(h.ctx.workspace, h.old);
    assert.match(h.events.at(-1)[1], /read failed/);
  });
}
