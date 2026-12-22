import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import vm from 'node:vm';

// Execute the actual app handlers, extracted by balanced brace scanning, under
// deterministic host-only UI/storage/provider stubs. No browser or network.
const source = readFileSync(new URL('../web/app.mjs', import.meta.url), 'utf8');
function definition(name) {
  const start = source.search(new RegExp(`(?:async )?function ${name}\\(`));
  assert.ok(start >= 0, `missing handler ${name}`);
  const brace = source.indexOf('{', start);
  let depth = 0;
  for (let i = brace; i < source.length; i++) {
    if (source[i] === '{') depth++;
    if (source[i] === '}' && --depth === 0) return source.slice(start, i + 1);
    if (source[i] !== '}') continue;
  }
  throw new Error(`unterminated ${name}`);
}

const handlers = ['invalidateAnalysis', 'runAnalysis', 'exportAnalysisJson',
  'exportAnalysisMarkdown', 'saveCell', 'resizeGrid', 'importGrid'];
const events = [];
const nodes = new Map();
function node(id) { if (!nodes.has(id)) nodes.set(id, { value: '', disabled: false }); return nodes.get(id); }
const state = {
  revision: 1, rows: 2, columns: 2, editChanged: true, resizeChanged: true,
  importReject: false, provider: null, pending: [], output: [], persisted: 0,
};
const workspace = {
  snapshot: () => ({ title: 'Grid', revision: state.revision, rows: state.rows,
    columns: state.columns, cells: Array.from({ length: state.rows * state.columns },
      () => ({ thesis: 'A', antithesis: '', synthesis: '' })) }),
  async editCell() { if (state.editChanged) state.revision++; return state.editChanged; },
  async resize(rows, columns) {
    if (!state.resizeChanged) return false;
    state.rows = rows; state.columns = columns; state.revision++; return true;
  },
};
const ctx = {
  workspace, selectedIndex: 0, analysisReport: null, events,
  $: (selector) => node(selector),
  editorValues: () => ({ thesis: 'B', antithesis: '', synthesis: '' }),
  editor: {}, multiplayerActive: () => false,
  status: (...args) => events.push(['status', ...args]),
  render: () => events.push(['render']),
  renderAnalysis() {
    node('#export-analysis-json').disabled = !ctx.analysisReport;
    node('#export-analysis-markdown').disabled = !ctx.analysisReport;
  },
  persistAndStatus: async () => { state.persisted++; },
  analysisProvider: () => state.provider,
  analyzeGrid: async (snapshot, { provider }) => provider
    ? new Promise((resolve, reject) => state.pending.push({ resolve, reject, snapshot }))
    : report(snapshot),
  analysisReportToJson: (value) => JSON.stringify(value),
  analysisReportToMarkdown: (value) => `revision=${value.grid.revision}`,
  download: (name, bytes) => {
    if (state.downloadFailure) throw new Error('download failed');
    state.output.push({ name, bytes });
  },
  hasDraft: () => false, confirmReplace: () => true, loadedCell: null,
  syncSetupFields: () => {},
  importInput: { value: '' },
  GridWorkspace: { importDocument: async () => {
    if (state.importReject) throw new Error('invalid provenance');
    return workspace;
  } },
};
function report(snapshot) {
  return { grid: { revision: snapshot.revision }, summary: 'OK', cells: [],
    engine: { mode: 'local' }, semanticProvider: null };
}
vm.createContext(ctx);
vm.runInContext(handlers.map(definition).join('\n'), ctx);
const call = (name, ...args) => vm.runInContext(name, ctx)(...args);
const enabled = () => !node('#export-analysis-json').disabled && !node('#export-analysis-markdown').disabled;
const check = (label, predicate) => { assert.ok(predicate(), label); console.log(`PASS ${label}`); };
const event = { preventDefault() {} };

await call('runAnalysis');
check('01 initial local run enables both exports', () => enabled() && ctx.analysisReport.grid.revision === 1);
call('exportAnalysisJson');
const external = state.output[0].bytes;
check('02 JSON download captures independent external bytes', () => JSON.parse(external).grid.revision === 1);
state.editChanged = false;
await call('saveCell', event);
check('03 no-op save retains sink/export', () => enabled() && ctx.analysisReport.grid.revision === 1);
state.editChanged = true;
await call('saveCell', event);
check('04 changed save invalidates both buttons, not downloaded bytes', () => !enabled() && !ctx.analysisReport && JSON.parse(external).grid.revision === 1);
await call('runAnalysis');
state.resizeChanged = false;
await call('resizeGrid');
check('05 no-op resize retains report', () => enabled());
state.resizeChanged = true;
node('#rows').value = '3'; node('#columns').value = '2';
await call('resizeGrid');
check('06 changed resize invalidates report', () => !enabled() && !ctx.analysisReport);
await call('runAnalysis');
state.importReject = true;
await call('importGrid', { text: async () => '{}' });
check('07 rejected import preserves current report', () => enabled());
state.importReject = false;
await call('importGrid', { text: async () => '{}' });
check('08 accepted import invalidates report', () => !enabled());
await call('runAnalysis');
check('09 local-only rerun restores export on current revision', () => enabled() && ctx.analysisReport.grid.revision === state.revision);
state.downloadFailure = true;
const before = ctx.analysisReport;
let failure = false;
try { call('exportAnalysisMarkdown'); } catch { failure = true; }
check('10 failed export throws without clearing sink or disabling buttons', () => failure && enabled() && ctx.analysisReport === before);
state.downloadFailure = false;
state.provider = {};
const pending = call('runAnalysis');
await Promise.resolve();
check('11 pending provider retains previous exportable sink', () => enabled() && state.pending.length === 1);
await call('saveCell', event);
check('12 mutation during pending provider clears sink', () => !enabled());
state.pending.shift().resolve(report({ revision: state.revision - 1 }));
await pending;
check('13 stale provider completion resurrects exportable old revision', () => enabled() && ctx.analysisReport.grid.revision !== state.revision);
call('exportAnalysisMarkdown');
check('14 stale report can be exported while external old JSON remains unchanged', () => state.output.at(-1).bytes === `revision=${state.revision - 1}` && JSON.parse(external).grid.revision === 1);
console.log('14 deterministic host-only export-state cases passed');
