import test from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { createHash } from 'node:crypto';
import vm from 'node:vm';

const source = readFileSync(new URL('../web/app.mjs', import.meta.url), 'utf8');
const isolate = (start, end) => source.slice(source.indexOf(start), source.indexOf(end, source.indexOf(start)));
const functions = isolate('function download(', 'function analysisProvider(') + '\n' + isolate('function exportAnalysisJson(', 'function cellLabel(');
assert.ok(functions.includes('function download('));
assert.ok(functions.includes('function exportAnalysisMarkdown('));

function harness({ report = { id: 'live' }, click = 'accept', fail = null, json = 'JSON', markdown = 'MD', initialArtifact = 'previous' } = {}) {
  const state = { status: 'previous status', artifact: initialArtifact, sink: report, anchors: [], urls: [], revoked: [], timers: [], clicks: 0, blobs: [] };
  const link = { hidden: false, href: '', download: '', click() { state.clicks++; if (fail === 'click' ) throw Error('click failed'); if (click === 'accept') state.artifact = this.download + ':' + state.blobs.at(-1).text; }, remove() { if (fail === 'remove') throw Error('remove failed'); state.anchors.splice(state.anchors.indexOf(this), 1); } };
  const context = {
    Blob: class { constructor(parts, options) { this.text = parts.join(''); this.type = options.type; state.blobs.push(this); if (fail === 'blob') throw Error('blob failed'); } },
    URL: { createObjectURL() { if (fail === 'url') throw Error('url failed'); const url = 'blob:test:' + (state.urls.length + 1); state.urls.push(url); return url; }, revokeObjectURL(url) { state.revoked.push(url); } },
    document: { createElement() { if (fail === 'create') throw Error('create failed'); return link; }, body: { append(node) { if (fail === 'append') throw Error('append failed'); state.anchors.push(node); } } },
    window: { setTimeout(fn) { if (fail === 'timer') throw Error('timer failed'); state.timers.push(fn); } },
    analysisReport: report,
    analysisReportToJson(value) { assert.equal(value, state.sink); if (fail === 'json') throw Error('json failed'); return json; },
    analysisReportToMarkdown(value) { assert.equal(value, state.sink); if (fail === 'markdown') throw Error('markdown failed'); return markdown; },
    status(value) { state.status = value; },
  };
  vm.createContext(context);
  vm.runInContext(functions, context);
  return { state, context, invoke(kind) { return vm.runInContext(kind === 'json' ? 'exportAnalysisJson()' : 'exportAnalysisMarkdown()', context); }, flush() { for (const fn of state.timers) fn(); } };
}

test('JSON accepted click: success, persisted artifact, clean anchor, pending URL', () => { const h = harness(); h.invoke('json'); assert.match(h.state.status, /JSON exported/); assert.equal(h.state.artifact, 'dialectic-grid.analysis.json:JSON'); assert.equal(h.state.anchors.length, 0); assert.equal(h.state.urls.length, 1); assert.equal(h.state.revoked.length, 0); h.flush(); assert.deepEqual(h.state.revoked, h.state.urls); });
test('Markdown accepted click: distinct filename, MIME and content', () => { const h = harness({ markdown: '# Report' }); h.invoke('markdown'); assert.equal(h.state.artifact, 'dialectic-grid.analysis.md:# Report'); assert.equal(h.state.blobs[0].type, 'text/markdown'); assert.match(h.state.status, /report exported/); });
test('ignored click: false success, previous artifact remains, report sink unchanged', () => { const h = harness({ click: 'ignore' }); const sink = h.state.sink; h.invoke('json'); assert.match(h.state.status, /exported/); assert.equal(h.state.artifact, 'previous'); assert.equal(h.state.sink, sink); assert.equal(h.state.clicks, 1); });
test('click throws: previous artifact and status retained, DOM and URL leak', () => { const h = harness({ fail: 'click' }); assert.throws(() => h.invoke('json'), /click failed/); assert.equal(h.state.artifact, 'previous'); assert.equal(h.state.status, 'previous status'); assert.equal(h.state.anchors.length, 1); assert.equal(h.state.urls.length, 1); assert.equal(h.state.timers.length, 0); });
test('remove throws after accepted click: artifact exists, stale status, anchor and URL leak', () => { const h = harness({ fail: 'remove' }); assert.throws(() => h.invoke('json'), /remove failed/); assert.equal(h.state.artifact, 'dialectic-grid.analysis.json:JSON'); assert.equal(h.state.status, 'previous status'); assert.equal(h.state.anchors.length, 1); assert.equal(h.state.revoked.length, 0); });
test('timer registration throws after accepted click: artifact exists and URL remains', () => { const h = harness({ fail: 'timer' }); assert.throws(() => h.invoke('markdown'), /timer failed/); assert.equal(h.state.artifact, 'dialectic-grid.analysis.md:MD'); assert.equal(h.state.anchors.length, 0); assert.equal(h.state.urls.length, 1); assert.equal(h.state.revoked.length, 0); assert.equal(h.state.status, 'previous status'); });
test('missing report: JSON and Markdown are true no-ops', () => { const h = harness({ report: null }); h.invoke('json'); h.invoke('markdown'); assert.equal(h.state.clicks, 0); assert.equal(h.state.blobs.length, 0); assert.equal(h.state.artifact, 'previous'); assert.equal(h.state.status, 'previous status'); });
test('JSON serializer throws: no URL, no DOM, no status, no artifact change', () => { const h = harness({ fail: 'json' }); assert.throws(() => h.invoke('json'), /json failed/); assert.equal(h.state.urls.length, 0); assert.equal(h.state.anchors.length, 0); assert.equal(h.state.artifact, 'previous'); assert.equal(h.state.status, 'previous status'); });
test('Markdown serializer failure independently isolated from JSON export', () => { const h = harness({ fail: 'markdown' }); assert.throws(() => h.invoke('markdown'), /markdown failed/); assert.equal(h.state.blobs.length, 0); assert.equal(h.state.artifact, 'previous'); h.invoke('json'); assert.equal(h.state.artifact, 'dialectic-grid.analysis.json:JSON'); });
test('URL allocation failure: no DOM, no artifact, status unchanged', () => { const h = harness({ fail: 'url' }); assert.throws(() => h.invoke('json'), /url failed/); assert.equal(h.state.anchors.length, 0); assert.equal(h.state.artifact, 'previous'); assert.equal(h.state.status, 'previous status'); });
test('append failure leaks URL without anchor, preserves previous artifact', () => { const h = harness({ fail: 'append' }); assert.throws(() => h.invoke('json'), /append failed/); assert.equal(h.state.urls.length, 1); assert.equal(h.state.revoked.length, 0); assert.equal(h.state.anchors.length, 0); assert.equal(h.state.artifact, 'previous'); });
test('sink identity persists across repeated ignored exports', () => { const report = { id: 'source', nested: { x: 1 } }; const h = harness({ report, click: 'ignore' }); h.invoke('markdown'); h.invoke('json'); assert.equal(h.state.sink, report); assert.equal(h.context.analysisReport, report); assert.deepEqual(report, { id: 'source', nested: { x: 1 } }); assert.equal(h.state.artifact, 'previous'); });

console.log('source sha256', createHash('sha256').update(source).digest('hex'));
