import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import { execFileSync } from 'node:child_process';
import * as base from '../../web/analysis.mjs';

const candidateSource = execFileSync('git', ['show', '7f07e44:web/analysis.mjs'], { encoding: 'utf8' });
const candidate = await import('data:text/javascript;base64,' + Buffer.from(candidateSource).toString('base64'));
const sha = (s) => createHash('sha256').update(Buffer.from(s, 'utf8')).digest('hex');
const snapshot = {
  title: 'Provenance | 🧪 **Markdown**\nsecond line', rows: 1, columns: 1, revision: 73,
  cells: [{
    thesis: 'All commuters agree | "quoted" — naïve 🚲.\nA 2025 study: n=1200 [1].',
    antithesis: 'Some disagree: https://example.test/research?q=a|b; 4 < 5.',
    synthesis: 'Compare evidence, then revise cautiously. **Not a conclusion.**',
  }],
};
const response = {
  summary: 'Provider 🧪 | multiline\n## heading', unsupportedClaims: [], fallacies: [],
  counterarguments: [{ note: 'quote " and pipe | plus emoji 🚲' }],
  evidenceAssessment: [], strengtheningSuggestions: [],
};
function deferred() {
  let resolve, reject;
  const promise = new Promise((yes, no) => { resolve = yes; reject = no; });
  return { promise, resolve, reject };
}
async function runCase(api, rev, mode) {
  // Emulate the actual UI retained-sink assignment: assignment only after await resolves.
  let sink = await api.analyzeGrid(snapshot, { now: () => '2026-11-21T18:00:00.000Z' });
  const original = sink;
  const before = [api.analysisReportToJson(sink), api.analysisReportToMarkdown(sink)];
  const pending = deferred();
  const provider = { analyze: async ({ localReport }) => {
    assert.equal(localReport.engine.mode, 'hybrid-api');
    assert.equal(localReport.grid.revision, 73);
    return pending.promise;
  } };
  const attempt = api.analyzeGrid(snapshot, { provider, now: () => '2026-11-21T18:00:01.000Z' })
    .then((r) => { sink = r; return 'resolved'; }, () => 'rejected');
  await Promise.resolve();
  assert.equal(sink, original);
  const whilePending = [api.analysisReportToJson(sink), api.analysisReportToMarkdown(sink)];
  assert.deepEqual(whilePending, before);
  if (mode === 'success') pending.resolve(response);
  else pending.reject(new Error('deterministic rejection'));
  const outcome = await attempt;
  const after = [api.analysisReportToJson(sink), api.analysisReportToMarkdown(sink)];
  const record = {
    revision: rev, mode, outcome, retainedIdentity: sink === original,
    engine: sink.engine, gridRevision: sink.grid.revision,
    providerError: sink.providerError ?? null,
    pendingJsonSha256: sha(whilePending[0]), pendingMarkdownSha256: sha(whilePending[1]),
    afterJsonSha256: sha(after[0]), afterMarkdownSha256: sha(after[1]),
    jsonBytes: Buffer.byteLength(after[0]), markdownBytes: Buffer.byteLength(after[1]),
    jsonEndsNewline: after[0].endsWith('\n'), markdownEndsNewline: after[1].endsWith('\n'),
    jsonEngineMode: JSON.parse(after[0]).engine.mode,
    markdownEngineLine: after[1].split('\n').find(x => x.startsWith('- Engine:')),
    markdownRevisionLine: after[1].split('\n').find(x => x.startsWith('- Grid revision:')),
  };
  if (mode === 'reject') assert.equal(sink === original, rev === 'baseline');
  return record;
}
for (const [rev, api] of [['baseline', base], ['candidate', candidate]]) {
  for (const mode of ['success', 'reject']) {
    console.log(JSON.stringify(await runCase(api, rev, mode)));
  }
}
