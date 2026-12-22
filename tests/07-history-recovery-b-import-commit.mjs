import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { createHash } from 'node:crypto';
import vm from 'node:vm';
import { GridWorkspace } from '../web/core.mjs';

const source = readFileSync(new URL('../web/app.mjs', import.meta.url), 'utf8');
const start = source.indexOf('async function importGrid(file) {');
const end = source.indexOf('\n$("#create-form")', start);
assert(start >= 0 && end > start, 'real importGrid source seam exists');
const implementation = source.slice(start, end);
const sha = (s) => createHash('sha256').update(s).digest('hex');
const checks = [];
function test(name, fn) { checks.push({ name, fn }); }
function deferred() {
  let resolve, reject;
  const promise = new Promise((yes, no) => { resolve = yes; reject = no; });
  return { promise, resolve, reject };
}
async function make(title) {
  return GridWorkspace.create({ title, rows: 2, columns: 2, author: 'fixture', timestamp: '2026-01-01T00:00:00.000Z' });
}
async function harness(options = {}) {
  let workspace = await make('old');
  let selectedIndex = 3;
  const events = [];
  const importInput = { value: 'chosen.json' };
  const context = {
    hasDraft: () => false, confirmReplace: () => true, loadedCell: null,
    GridWorkspace, importInput,
    multiplayerActive: () => Boolean(options.multiplayer),
    status: (message, kind) => events.push(['status', message, kind]),
    syncSetupFields: () => events.push(['sync', workspace.snapshot().title]),
    render: () => events.push(['render', workspace.snapshot().title]),
    invalidateAnalysis: () => events.push(['invalidate']),
    persistAndStatus: async (message) => {
      events.push(['persist', workspace.snapshot().title]);
      if (options.persistReject) throw Error('storage failed');
      events.push(['status', options.persistFalse ? `${message} Local recovery unavailable; export the grid to keep a portable copy.` : `${message} Local recovery updated.`]);
    },
  };
  const script = new vm.Script(`(function () { let workspace, selectedIndex; ${implementation}; return { set(w,i) { workspace=w; selectedIndex=i; }, get() { return { workspace, selectedIndex }; }, importGrid }; })()`);
  const app = script.runInNewContext(context);
  app.set(workspace, selectedIndex);
  return { app, events, importInput, initial: workspace };
}
const file = (text) => ({ text: async () => text });
const valid = async (title) => JSON.stringify(JSON.parse(await (await make(title)).exportJson()));

test('valid import replaces identity and resets selectedIndex', async () => {
  const h = await harness(); await h.app.importGrid(file(await valid('new')));
  assert.equal(h.app.get().workspace.snapshot().title, 'new'); assert.equal(h.app.get().selectedIndex, 0);
  assert.notEqual(h.app.get().workspace, h.initial); assert.equal(h.importInput.value, '');
});
test('accepted import preserves imported revision and chain tip', async () => {
  const original = await make('edited'); await original.editCell(1, { thesis: 'T', antithesis: '', synthesis: '' }, {author:'fixture',timestamp:'2026-01-02T00:00:00.000Z'});
  const h = await harness(); await h.app.importGrid(file(await original.exportJson()));
  assert.equal(h.app.get().workspace.snapshot().revision, 1); assert.equal(h.app.get().workspace.chainTip, original.chainTip);
});
test('post-import edit extends imported chain', async () => {
  const original = await make('chain'); const h = await harness(); await h.app.importGrid(file(await original.exportJson()));
  await h.app.get().workspace.editCell(0, {thesis:'next',antithesis:'',synthesis:''},{author:'fixture',timestamp:'2026-01-03T00:00:00.000Z'});
  assert.equal(h.app.get().workspace.snapshot().revision, 1); assert.equal(h.app.get().workspace.provenance().length, 2);
  await h.app.get().workspace.verify();
});
test('malformed JSON rejects without changing identity, selection or persistence', async () => {
  const h = await harness(); await h.app.importGrid(file('{'));
  assert.equal(h.app.get().workspace, h.initial); assert.equal(h.app.get().selectedIndex, 3);
  assert(!h.events.some(e => e[0] === 'persist')); assert.match(h.events.at(-1)[1], /Import rejected/);
});
test('schema rejection is atomic', async () => {
  const h = await harness(); await h.app.importGrid(file('{}'));
  assert.equal(h.app.get().workspace, h.initial); assert.equal(h.app.get().selectedIndex, 3);
});
test('tampered chainTip rejection is atomic', async () => {
  const body = JSON.parse(await valid('tamper')); body.chainTip = 'wrong'; const h = await harness(); await h.app.importGrid(file(JSON.stringify(body)));
  assert.equal(h.app.get().workspace, h.initial); assert(!h.events.some(e => e[0] === 'render'));
});
test('file.text rejection is atomic', async () => {
  const h = await harness(); const d = deferred(); const p = h.app.importGrid({text: () => d.promise}); d.reject(Error('read failed')); await p;
  assert.equal(h.app.get().workspace, h.initial); assert.equal(h.app.get().selectedIndex, 3); assert.equal(h.importInput.value, '');
});
test('deferred read leaves prior state untouched until resolved', async () => {
  const h = await harness(); const d = deferred(); const p = h.app.importGrid({text: () => d.promise});
  assert.equal(h.app.get().workspace, h.initial); assert.equal(h.app.get().selectedIndex, 3);
  d.resolve(await valid('deferred')); await p; assert.equal(h.app.get().workspace.snapshot().title, 'deferred');
});
test('persistence failure occurs after in-memory commit', async () => {
  const h = await harness({persistReject:true}); await h.app.importGrid(file(await valid('committed')));
  assert.equal(h.app.get().workspace.snapshot().title, 'committed'); assert.equal(h.app.get().selectedIndex, 0);
  assert.match(h.events.at(-1)[1], /Import rejected: storage failed/);
});
test('reported unavailable persistence still commits import', async () => {
  const h = await harness({persistFalse:true}); await h.app.importGrid(file(await valid('no-storage')));
  assert.equal(h.app.get().workspace.snapshot().title, 'no-storage'); assert(h.events.some(e => /Local recovery unavailable/.test(e[1])));
});
test('multiplayer gate does not read file or mutate workspace', async () => {
  const h = await harness({multiplayer:true}); await h.app.importGrid({text: () => {throw Error('unexpected read')}});
  assert.equal(h.app.get().workspace, h.initial); assert.equal(h.app.get().selectedIndex, 3);
});
test('overlapping imports resolve in completion order, not invocation order', async () => {
  const h = await harness(); const a=deferred(), b=deferred();
  const p1=h.app.importGrid({text:()=>a.promise}); const p2=h.app.importGrid({text:()=>b.promise});
  b.resolve(await valid('second')); await p2; a.resolve(await valid('first')); await p1;
  assert.equal(h.app.get().workspace.snapshot().title, 'first');
});

for (const {name,fn} of checks) { await fn(); console.log(`PASS ${name}`); }
console.log(`${checks.length} PASS; app.mjs SHA256 ${sha(source)}; extracted importGrid SHA256 ${sha(implementation)}`);
