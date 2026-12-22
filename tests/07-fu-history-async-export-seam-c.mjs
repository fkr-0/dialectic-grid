import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { createHash } from 'node:crypto';

// Host-only seam: execute the exact app function bodies from each pinned Git blob.
const pins = ['25b4265de3afcd0847f22a4fe389b73e6662857a', '7f07e440acdb1cd5dc9b975ec1f69b23424e27e5'];
const source = (pin, path) => execFileSync('git', ['show', `${pin}:${path}`], { encoding: 'utf8' });
const sha = (bytes) => createHash('sha256').update(bytes).digest('hex');
const take = (src, name) => {
  const asyncStart = src.indexOf(`async function ${name}(`);
  const start = asyncStart >= 0 ? asyncStart : src.indexOf(`function ${name}(`);
  assert.ok(start >= 0, name);
  const next = src.indexOf('\nfunction ', start + 1);
  const nextAsync = src.indexOf('\nasync function ', start + 1);
  const end = Math.min(...[next, nextAsync].filter((v) => v > start));
  return src.slice(start, Number.isFinite(end) ? end : undefined);
};
const deferred = () => { let resolve, reject; const promise = new Promise((a, b) => { resolve = a; reject = b; }); return { promise, resolve, reject }; };

for (const pin of pins) {
  const app = source(pin, 'web/app.mjs');
  const analysis = source(pin, 'web/analysis.mjs');
  const converters = await import(`data:text/javascript;base64,${Buffer.from(analysis).toString('base64')}`);
  let seq = 0;
  const findings = [];
  const makeReport = (title, revision) => ({
    schema: converters.ANALYSIS_SCHEMA, grid: { title, revision, populatedCells: 0 },
    generatedAt: '2026-11-21T00:00:00.000Z', engine: { name: 'engine', version: '1', mode: 'local', limitations: [] },
    totals: { cells: 0, averageStrength: 0, averageEvidence: 0, unsupportedClaims: 0, possibleFallacies: 0 },
    summary: `RESULT-${title}`, cells: [], semanticProvider: null,
  });
  const deferredRuns = [];
  const downloads = [];
  const statuses = [];
  const elements = new Map([['#run-analysis', { disabled: false }]]);
  const harness = new Function('deps', `
    let analysisReport = null;
    const { analyzeGrid, workspace, analysisProvider, renderAnalysis, download, status, analysisReportToJson, analysisReportToMarkdown, $, deferredRuns } = deps;
    ${take(app, 'invalidateAnalysis')}
    ${take(app, 'runAnalysis')}
    ${take(app, 'exportAnalysisJson')}
    ${take(app, 'exportAnalysisMarkdown')}
    return { runAnalysis, invalidateAnalysis, exportAnalysisJson, exportAnalysisMarkdown, peek: () => analysisReport };
  `)({
    analyzeGrid: () => { const d = deferred(); deferredRuns.push(d); return d.promise; },
    workspace: { snapshot: () => ({ revision: ++seq }) }, analysisProvider: () => null,
    renderAnalysis: () => {}, download: (name, bytes, type) => downloads.push({ name, bytes, type, sha256: sha(Buffer.from(bytes)) }),
    status: (...x) => statuses.push(x), analysisReportToJson: converters.analysisReportToJson,
    analysisReportToMarkdown: converters.analysisReportToMarkdown, $: (key) => elements.get(key), deferredRuns,
  });
  const check = (id, expected, actual) => { assert.equal(actual, expected); findings.push({ id, expected, observed: actual }); };
  const run0 = harness.runAnalysis();
  harness.invalidateAnalysis();
  check('01-invalidation-while-pending', null, harness.peek());
  deferredRuns[0].resolve(makeReport('OLD', 1)); await run0;
  check('02-stale-promise-resurrects', 'OLD', harness.peek()?.grid.title);
  harness.exportAnalysisJson();
  check('03-json-byte-exact', converters.analysisReportToJson(makeReport('OLD', 1)), downloads.at(-1).bytes);
  harness.exportAnalysisMarkdown();
  check('04-markdown-byte-exact', converters.analysisReportToMarkdown(makeReport('OLD', 1)), downloads.at(-1).bytes);
  const old = harness.runAnalysis();
  const newer = harness.runAnalysis();
  deferredRuns[2].resolve(makeReport('NEW', 3)); await newer;
  check('05-new-run-first', 'NEW', harness.peek()?.grid.title);
  deferredRuns[1].resolve(makeReport('OLD-LATE', 2)); await old;
  check('06-old-run-overwrites-new', 'OLD-LATE', harness.peek()?.grid.title);
  harness.exportAnalysisJson();
  check('07-export-after-old-overwrite', 'OLD-LATE', JSON.parse(downloads.at(-1).bytes).grid.title);
  harness.invalidateAnalysis();
  const before = downloads.length;
  harness.exportAnalysisJson(); harness.exportAnalysisMarkdown();
  check('08-programmatic-export-after-invalidate', before, downloads.length);
  const pending = harness.runAnalysis();
  harness.exportAnalysisJson();
  check('09-quick-click-pending-no-payload', before, downloads.length);
  deferredRuns[3].resolve(makeReport('LATE', 4)); await pending;
  harness.exportAnalysisMarkdown();
  check('10-post-pending-export-payload', 'LATE', downloads.at(-1).bytes.includes('RESULT-LATE') ? 'LATE' : 'missing');
  console.log(JSON.stringify({ pin, appSha256: sha(Buffer.from(app)), analysisSha256: sha(Buffer.from(analysis)),
    tests: findings.length, findings, payloads: downloads.map(({ name, bytes, type, sha256 }) => ({ name, type, sha256, byteLength: Buffer.byteLength(bytes), utf8: bytes })) }, null, 2));
}
