import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { createHash } from 'node:crypto';

const fixedNow = () => '2026-11-21T00:00:00.000Z';
const snapshot = () => ({ title: 'Original', rows: 1, columns: 1, revision: 3,
  cells: [{ thesis: 'Because evidence supports the claim', antithesis: 'Some disagree', synthesis: 'Consider both' }] });
const advisory = () => ({ summary: 'Original advisory', unsupportedClaims: [{ note: 'Original note' }],
  fallacies: [], counterarguments: [], evidenceAssessment: [], strengtheningSuggestions: [] });
const sha = value => createHash('sha256').update(value).digest('hex');
const cases = [
  ['title-after', (s, a, r) => { s.title = 'Mutated'; }],
  ['revision-after', s => { s.revision = 999; }],
  ['cell-text-after', s => { s.cells[0].thesis = 'Mutated thesis'; }],
  ['cell-alias-after', s => { const alias = s.cells[0]; alias.antithesis = 'Mutated alias'; }],
  ['cell-array-after', s => { s.cells.push({ thesis: '', antithesis: '', synthesis: '' }); }],
  ['advisory-after', (s, a) => { a.summary = 'Mutated advisory'; a.unsupportedClaims[0].note = 'Mutated note'; }],
  ['provider-local-report', (s, a, r) => { r.grid.title = 'Provider changed title'; r.summary = 'Provider changed summary'; }],
  ['pending-provider-input', (s, a) => { s.title = 'Changed during await'; a.summary = 'Changed during await'; }],
];

for (const ref of ['25b4265', '7f07e44']) {
  const source = execFileSync('git', ['show', `${ref}:web/analysis.mjs`], { encoding: 'utf8' });
  const api = await import('data:text/javascript;base64,' + Buffer.from(source).toString('base64'));
  let changed = 0;
  let stable = 0;
  for (const [name, mutate] of cases) {
    const base = await api.analyzeGrid(snapshot(), { now: fixedNow, provider: { analyze: async () => advisory() } });
    const expected = [api.analysisReportToJson(base), api.analysisReportToMarkdown(base)];
    const s = snapshot();
    const a = advisory();
    let capturedReport;
    let release;
    const gate = new Promise(resolve => { release = resolve; });
    const pending = api.analyzeGrid(s, { now: fixedNow, provider: { analyze: async ({ localReport }) => {
      capturedReport = localReport;
      if (name === 'provider-local-report') mutate(s, a, localReport);
      if (name === 'pending-provider-input') await gate;
      return a;
    } } });
    if (name === 'pending-provider-input') {
      await Promise.resolve();
      mutate(s, a, capturedReport);
      release();
    }
    const actualReport = await pending;
    if (name !== 'pending-provider-input' && name !== 'provider-local-report') mutate(s, a, actualReport);
    const actual = [api.analysisReportToJson(actualReport), api.analysisReportToMarkdown(actualReport)];
    const equal = expected.every((value, i) => value === actual[i]);
    if (equal) stable++; else changed++;
    console.log(JSON.stringify({ ref, case: name, equal, expectedJsonSha256: sha(expected[0]),
      actualJsonSha256: sha(actual[0]), expectedMdSha256: sha(expected[1]), actualMdSha256: sha(actual[1]) }));
  }
  assert.equal(stable + changed, 8);
  console.log(JSON.stringify({ ref, cases: 8, stable, changed }));
}
