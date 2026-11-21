// Host-only source-extracted handler test. No browser, fetch or application edits.
import assert from 'node:assert/strict';
import { readFileSync, writeFileSync } from 'node:fs';
import { createHash } from 'node:crypto';
import { runInNewContext } from 'node:vm';

const source = readFileSync(new URL('../../web/app.mjs', import.meta.url), 'utf8');
const begin = source.indexOf('async function runAnalysis() {');
const end = source.indexOf('\nfunction cellLabel(', begin);
assert(begin >= 0 && end > begin);
const handlers = source.slice(begin, end);
const sourceSha256 = createHash('sha256').update(source).digest('hex');
const handlerSha256 = createHash('sha256').update(handlers).digest('hex');
const output = [];

function harness() {
  const pending = [];
  const reports = [];
  const downloads = [];
  const statuses = [];
  const button = { disabled: false };
  const exportJson = { disabled: true };
  const exportMd = { disabled: true };
  const nodes = { '#run-analysis': button };
  const context = {
    analysisReport: null,
    $: (id) => nodes[id],
    workspace: { snapshot: () => ({ sequence: pending.length + 1 }) },
    analysisProvider: () => null,
    analyzeGrid: (snapshot) => new Promise((resolve, reject) => pending.push({ snapshot, resolve, reject })),
    status: (message, kind) => statuses.push({ message, kind }),
    renderAnalysis: () => {
      exportJson.disabled = !context.analysisReport;
      exportMd.disabled = !context.analysisReport;
      reports.push(context.analysisReport);
    },
    analysisReportToJson: (report) => JSON.stringify({ identity: report.identity }),
    analysisReportToMarkdown: (report) => '# ' + report.identity,
    download: (name, value, type) => downloads.push({ name, value, type, report: context.analysisReport }),
  };
  runInNewContext(handlers, context);
  const settle = async (slot, failure = false) => {
    const p = pending[slot];
    assert(p);
    if (failure) p.reject(Error('reject-' + slot));
    else p.resolve({ identity: 'R' + slot, engine: { mode: 'local' } });
    await Promise.resolve();
    await Promise.resolve();
  };
  return { context, pending, reports, downloads, statuses, button, exportJson, exportMd, settle };
}

async function caseRun(name, count, order, options = {}) {
  const h = harness();
  const starts = Array.from({ length: count }, () => h.context.runAnalysis());
  assert.equal(h.pending.length, count);
  assert.equal(h.button.disabled, true);
  assert.equal(h.exportJson.disabled, true);
  const chronology = [{ event: 'start', disabled: h.button.disabled, pending: count, exportEnabled: !h.exportJson.disabled }];
  for (const slot of order) {
    await h.settle(slot, options.reject === slot);
    chronology.push({ event: 'settle-' + slot, disabled: h.button.disabled, report: h.context.analysisReport?.identity ?? null, exportEnabled: !h.exportJson.disabled });
    h.context.exportAnalysisJson();
    h.context.exportAnalysisMarkdown();
  }
  await Promise.all(starts);
  assert.equal(h.button.disabled, false);
  const lastSuccess = [...order].reverse().find(slot => slot !== options.reject);
  assert.equal(h.context.analysisReport?.identity, lastSuccess === undefined ? undefined : 'R' + lastSuccess);
  const expectedExports = order.filter((_, i) => order.slice(0, i + 1).some(slot => slot !== options.reject)).length;
  assert.equal(h.downloads.length, expectedExports * 2);
  let exportIndex = 0;
  for (let i = 0; i < count; i++) {
    const expected = [...order.slice(0, i + 1)].reverse().find(slot => slot !== options.reject);
    if (expected === undefined) continue;
    assert.equal(h.downloads[2 * exportIndex].report?.identity, 'R' + expected);
    assert.strictEqual(h.downloads[2 * exportIndex].report, h.downloads[2 * exportIndex + 1].report);
    exportIndex++;
  }
  output.push({ name, count, order, reject: options.reject ?? null, chronology, exportIdentity: h.downloads.map(x => x.report?.identity ?? null), pass: true });
}

for (const order of [[0,1],[1,0]]) await caseRun('two-' + order.join(''), 2, order);
for (const order of [[0,1,2],[0,2,1],[1,0,2],[1,2,0],[2,0,1],[2,1,0]]) {
  await caseRun('three-' + order.join(''), 3, order);
}
await caseRun('three-reject-earliest', 3, [0,2,1], { reject: 0 });
await caseRun('three-reject-latest', 3, [2,0,1], { reject: 1 });
const h = harness();
h.context.exportAnalysisJson();
h.context.exportAnalysisMarkdown();
assert.equal(h.downloads.length, 0);
output.push({ name: 'guard-no-report', pass: true, downloads: 0 });
const evidence = { baseline: '25b4265', sourceSha256, handlerSha256, cases: output, total: output.length, status: 'PASS' };
const target = new URL('./07-fu-history-handler-reentrancy.results.json', import.meta.url);
writeFileSync(target, JSON.stringify(evidence, null, 2) + '\n');
console.log(JSON.stringify({ total: output.length, status: evidence.status, sourceSha256, handlerSha256 }));
