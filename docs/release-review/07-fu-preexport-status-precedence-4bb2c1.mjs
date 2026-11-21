// Host-only evidence harness: invokes unmodified app functions and authentic analysis exports.
import fs from 'node:fs';
import assert from 'node:assert/strict';
import { analyzeGrid, analysisReportToJson, analysisReportToMarkdown } from '../../web/analysis.mjs';

const source = fs.readFileSync(new URL('../../web/app.mjs', import.meta.url), 'utf8');
const start = source.indexOf('function invalidateAnalysis()');
const end = source.indexOf('function cellLabel(', start);
assert(start >= 0 && end > start);
const actualFunctions = source.slice(start, end);
const snapshot = {
  title: 'Deferred precedence', rows: 1, columns: 1, revision: 1,
  cells: [{ thesis: 'Claim with evidence', antithesis: 'Counterclaim', synthesis: 'Synthesis' }],
};

for (const sequence of [['json'], ['markdown'], ['json', 'markdown'], ['markdown', 'json']]) {
  const timeline = [];
  let rejectPending;
  let hybrid = false;
  const pending = new Promise((_, reject) => { rejectPending = reject; });
  const status = (message, kind = 'info') => timeline.push({ kind: 'status', message, level: kind });
  const download = (name, content) => timeline.push({ kind: 'download', name, bytes: Buffer.byteLength(content) });
  const $ = () => ({ disabled: false });
  const workspace = { snapshot: () => snapshot };
  const analysisProvider = () => hybrid ? { analyze: () => pending } : null;
  const renderAnalysis = () => timeline.push({ kind: 'render' });
  const harness = new Function('analyzeGrid', 'analysisReportToJson', 'analysisReportToMarkdown', '$', 'workspace', 'analysisProvider', 'renderAnalysis', 'status', 'download',
    `let analysisReport = null; ${actualFunctions}; return { runAnalysis, exportAnalysisJson, exportAnalysisMarkdown, getReport: () => analysisReport };`);
  const app = harness(analyzeGrid, analysisReportToJson, analysisReportToMarkdown, $, workspace, analysisProvider, renderAnalysis, status, download);
  await app.runAnalysis();
  assert.equal(app.getReport().engine.mode, 'local');
  const original = app.getReport();
  hybrid = true;
  const second = app.runAnalysis();
  await Promise.resolve();
  rejectPending(new Error('deferred provider failure'));
  await second;
  assert.strictEqual(app.getReport(), original);
  for (const operation of sequence) {
    if (operation === 'json') app.exportAnalysisJson();
    else app.exportAnalysisMarkdown();
  }
  const statuses = timeline.filter((event) => event.kind === 'status').map((event) => `${event.level}:${event.message}`);
  assert.equal(statuses[2], 'info:Analyzing the current argument grid…');
  assert.equal(statuses[3], 'error:Analysis failed: deferred provider failure');
  assert(statuses.at(-1).startsWith('good:'));
  console.log(JSON.stringify({ sequence, statuses, downloads: timeline.filter((event) => event.kind === 'download'), reportRetained: true }));
}
