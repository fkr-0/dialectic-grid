import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import vm from 'node:vm';

// Source-coupled host harness: execute the actual three function bodies, with
// only DOM/storage/core boundaries substituted. No browser is claimed.
const refs = ['25b4265de3afcd0847f22a4fe389b73e6662857a', '7f07e440acdb1cd5dc9b975ec1f69b23424e27e5'];
const pick = (source, name, next) => {
  const from = source.indexOf(`async function ${name}(`);
  const to = source.indexOf(next, from);
  assert.ok(from >= 0 && to > from, `missing source function ${name}`);
  return source.slice(from, to);
};

let assertions = 0;
for (const ref of refs) {
  const source = execFileSync('git', ['show', `${ref}:web/app.mjs`], { encoding: 'utf8' });
  const sha = createHash('sha256').update(source).digest('hex');
  const functions = [
    pick(source, 'persistWorkspace', 'async function persistAndStatus'),
    pick(source, 'persistAndStatus', 'function cellState'),
    pick(source, 'importGrid', '$("#create-form")'),
  ].join('\n');
  const run = async ({ fileText = '{"id":"new"}', old = 'old', setError, exportError, importError, statusError, multiplayer = false, importStatusReject = false } = {}) => {
    let memory = { id: old };
    let stored = JSON.stringify(memory);
    const messages = [];
    const activity = [];
    const importInput = { value: 'selection' };
    const context = {
      window: { localStorage: { setItem(_key, value) { activity.push('set'); if (setError) throw setError; stored = value; }, getItem() { return stored; } } },
      STORAGE_KEY: 'fixture',
      workspace: { id: old, async exportJson() { if (exportError) throw exportError; return JSON.stringify({ id: old }); } },
      GridWorkspace: { async importDocument(doc) { activity.push('verify'); if (importError) throw importError; return { id: doc.id, async exportJson() { if (exportError) throw exportError; return JSON.stringify({ id: doc.id }); } }; } },
      importInput,
      multiplayerActive: () => multiplayer,
      selectedIndex: 8,
      syncSetupFields: () => activity.push('sync'),
      render: () => activity.push('render'),
      invalidateAnalysis: () => activity.push('invalidate'),
      status: (msg, kind) => { if (statusError) throw statusError; messages.push({ msg, kind }); },
    };
    vm.createContext(context);
    vm.runInContext(`${functions}\nthis.callImport = importGrid;`, context);
    if (importStatusReject) vm.runInContext('persistAndStatus = async () => { throw Error("status rejected"); };', context);
    let thrown;
    try { await context.callImport({ text: async () => fileText }); } catch (error) { thrown = error; }
    memory = { id: context.workspace.id };
    return { memory, stored: JSON.parse(stored), messages, activity, importInput, selectedIndex: context.selectedIndex, thrown };
  };
  const checks = [
    ['successful import is durable', {}, x => { assert.equal(x.memory.id, 'new'); assert.equal(x.stored.id, 'new'); assert.match(x.messages.at(-1).msg, /Local recovery updated/); assert.equal(x.messages.at(-1).kind, 'good'); }],
    ['quota throw preserves new memory and old disk', { setError: new Error('QuotaExceededError') }, x => { assert.equal(x.memory.id, 'new'); assert.equal(x.stored.id, 'old'); assert.match(x.messages.at(-1).msg, /Local recovery unavailable/); assert.equal(x.messages.at(-1).kind, 'info'); }],
    ['security throw has same warning', { setError: new Error('SecurityError') }, x => { assert.equal(x.memory.id, 'new'); assert.equal(x.stored.id, 'old'); assert.equal(x.messages.at(-1).kind, 'info'); }],
    ['export rejection is swallowed as persistence failure', { exportError: new Error('serialization') }, x => { assert.equal(x.memory.id, 'new'); assert.equal(x.stored.id, 'old'); assert.match(x.messages.at(-1).msg, /Local recovery unavailable/); }],
    ['unexpected status pipeline rejection mislabels accepted import', { importStatusReject: true }, x => { assert.equal(x.memory.id, 'new'); assert.equal(x.stored.id, 'old'); assert.match(x.messages.at(-1).msg, /^Import rejected: status rejected/); }],
    ['status display exception mislabels persisted import', { statusError: new Error('UI broken') }, x => { assert.equal(x.memory.id, 'new'); assert.equal(x.stored.id, 'new'); assert.ok(x.thrown); }],
    ['malformed JSON leaves prior revision', { fileText: '{oops' }, x => { assert.equal(x.memory.id, 'old'); assert.equal(x.stored.id, 'old'); assert.match(x.messages.at(-1).msg, /^Import rejected:/); }],
    ['verification rejection leaves prior revision', { importError: new Error('audit mismatch') }, x => { assert.equal(x.memory.id, 'old'); assert.equal(x.stored.id, 'old'); assert.match(x.messages.at(-1).msg, /audit mismatch/); }],
    ['multiplayer gate leaves prior revision', { multiplayer: true }, x => { assert.equal(x.memory.id, 'old'); assert.equal(x.stored.id, 'old'); assert.deepEqual(x.activity, []); }],
    ['failure still finalizes input selection', { setError: new Error('quota') }, x => { assert.equal(x.importInput.value, ''); assert.equal(x.selectedIndex, 0); assert.deepEqual(x.activity.slice(0, 4), ['verify', 'sync', 'render', 'invalidate']); }],
  ];
  for (const [label, options, verify] of checks) {
    const result = await run(options);
    verify(result);
    assertions++;
    console.log(`PASS ${ref.slice(0, 7)} ${label}`);
  }
  // Reload in web/app.mjs bootstrap reads persisted bytes, not in-memory state.
  assert.match(source, /const stored = window\.localStorage\.getItem\(STORAGE_KEY\)/);
  assert.match(source, /workspace = await GridWorkspace\.importDocument\(JSON\.parse\(stored\)\)/);
  console.log(`SOURCE ${ref.slice(0, 7)} app.mjs sha256=${sha}`);
}
console.log(`${assertions} deterministic host cases passed`);
