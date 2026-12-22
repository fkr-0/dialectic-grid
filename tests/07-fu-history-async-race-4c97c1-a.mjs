import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import vm from 'node:vm';
import { test } from 'node:test';

// Verbatim source-function extraction, with deterministic deferred analysis transport.
const source = ref => execFileSync('git', ['show', ref + ':web/app.mjs'], { encoding: 'utf8' });
const slice = (s, a, b) => {
  const start = s.indexOf(a), end = s.indexOf(b, start + 1);
  assert.ok(start >= 0 && end > start, a);
  return s.slice(start, end);
};
function defer() {
  let resolve, reject;
  const promise = new Promise((a, b) => { resolve = a; reject = b; });
  return { promise, resolve, reject };
}
function setup(ref) {
  const s = source(ref), nodes = new Map(), pending = [], downloads = [];
  const $ = key => {
    if (!nodes.has(key)) nodes.set(key, {
      disabled: false, textContent: '', dataset: {}, children: [],
      replaceChildren() { this.children = []; },
      append(...items) { this.children.push(...items); },
    });
    return nodes.get(key);
  };
  const ctx = vm.createContext({
    $, pending, downloads, analysisReport: null,
    workspace: { snapshot: () => ({ title: 'OLD', revision: 0 }) },
    analysisProvider: () => ({ analyze: true }),
    analyzeGrid: snapshot => {
      const d = defer();
      pending.push({ ...d, snapshot });
      return d.promise;
    },
    status: (message, kind) => { $('#status').textContent = message; $('#status').dataset.kind = kind; },
    document: { createElement: () => ({ append() {}, textContent: '' }) },
    analysisReportToJson: JSON.stringify,
    analysisReportToMarkdown: report => report.summary,
    download: (...a) => downloads.push(a),
  });
  const code = [
    slice(s, 'function renderAnalysis()', '\nfunction invalidateAnalysis()'),
    slice(s, 'function invalidateAnalysis()', '\nasync function runAnalysis()'),
    slice(s, 'async function runAnalysis()', '\nfunction exportAnalysisJson()'),
    slice(s, 'function exportAnalysisJson()', '\nfunction exportAnalysisMarkdown()'),
    slice(s, 'function exportAnalysisMarkdown()', '\nfunction cellLabel('),
  ].join('\n');
  vm.runInContext(code, ctx);
  const invoke = expression => vm.runInContext(expression, ctx);
  const mutate = kind => {
    ctx.workspace = { snapshot: () => ({ title: 'NEW-' + kind, revision: 1 }) };
    invoke('invalidateAnalysis()');
  };
  const report = name => ({ summary: name, engine: { mode: 'hybrid-api' }, cells: [], semanticProvider: null });
  return { $, pending, downloads, invoke, mutate, report };
}
for (const ref of ['25b4265', '7f07e44']) {
  for (const kind of ['saveCell', 'resizeGrid', 'importGrid']) {
    test(ref + ' ' + kind + ' late success restores stale report and exports', async () => {
      const h = setup(ref), run = h.invoke('runAnalysis()');
      assert.equal(h.pending[0].snapshot.title, 'OLD');
      h.mutate(kind);
      assert.equal(h.$('#export-analysis-json').disabled, true);
      assert.equal(h.$('#export-analysis-markdown').disabled, true);
      h.pending[0].resolve(h.report('STALE-HYBRID'));
      await run;
      assert.equal(h.$('#analysis-summary').textContent, 'STALE-HYBRID');
      assert.equal(h.$('#export-analysis-json').disabled, false);
      assert.equal(h.$('#export-analysis-markdown').disabled, false);
      h.invoke('exportAnalysisJson()');
      h.invoke('exportAnalysisMarkdown()');
      assert.equal(h.downloads.length, 2);
      assert.match(h.downloads[0][1], /STALE-HYBRID/);
    });
    test(ref + ' ' + kind + ' late rejection overwrites status', async () => {
      const h = setup(ref), run = h.invoke('runAnalysis()');
      h.mutate(kind);
      h.$('#status').textContent = 'Mutation succeeded';
      h.pending[0].reject(new Error('late failure'));
      await run;
      assert.match(h.$('#status').textContent, /Analysis failed: late failure/);
      assert.equal(h.$('#export-analysis-json').disabled, true);
      assert.equal(h.$('#run-analysis').disabled, false);
    });
  }
  test(ref + ' out-of-order completions allow old result to overwrite new', async () => {
    const h = setup(ref), first = h.invoke('runAnalysis()');
    h.mutate('saveCell');
    const second = h.invoke('runAnalysis()');
    h.pending[1].resolve(h.report('FRESH'));
    await second;
    assert.equal(h.$('#analysis-summary').textContent, 'FRESH');
    h.pending[0].resolve(h.report('STALE'));
    await first;
    assert.equal(h.$('#analysis-summary').textContent, 'STALE');
  });
  test(ref + ' old finally reenables run while newer request is pending', async () => {
    const h = setup(ref), first = h.invoke('runAnalysis()');
    h.mutate('resizeGrid');
    const second = h.invoke('runAnalysis()');
    h.pending[0].resolve(h.report('STALE'));
    await first;
    assert.equal(h.$('#run-analysis').disabled, false);
    h.pending[1].resolve(h.report('FRESH'));
    await second;
  });
}
