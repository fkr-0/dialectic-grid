import test from 'node:test';
import assert from 'node:assert/strict';
import { analyzeGrid, createOpenAICompatibleProvider } from '../web/analysis.mjs';

const snapshot = { title: 'Concat probe', rows: 1, columns: 1, revision: 1,
  cells: [{ thesis: 'A claim', antithesis: 'A counterclaim', synthesis: 'A compromise' }] };
const object = (summary) => ({ summary, unsupportedClaims: [], fallacies: [], counterarguments: [], evidenceAssessment: [], strengtheningSuggestions: [] });
const json = (summary) => JSON.stringify(object(summary));
const cases = [
  ['split-token', ['{"sum', 'mary":"split-token","unsupportedClaims":[],"fallacies":[],"counterarguments":[],"evidenceAssessment":[],"strengtheningSuggestions":[]}'], 'split-token'],
  ['adjacent-documents', [json('first'), json('second')], null],
  ['string-fusion', [json('good').split('good')[0] + 'go', 'od' + json('good').split('good')[1]], 'good'],
  ['empty-leading-trailing', ['', json('empty'), ''], 'empty'],
  ['permuted-token-parts', ['"permute","unsupportedClaims":[],"fallacies":[],"counterarguments":[],"evidenceAssessment":[],"strengtheningSuggestions":[]}', '{"summary":'], null],
  ['permuted-independent-whitespace', [' ', json('space'), '\n'], 'space'],
  ['ignored-nontext-part', [json('kept').slice(0, 15), { type: 'image', image_url: 'data:test' }, json('kept').slice(15)], 'kept'],
  ['split-array-delimiters', [json('array').replace('[]', '['), ']'], null],
  ['split-escape-sequence', [json('a\nb').split('\\n')[0] + '\\', 'n' + json('a\nb').split('\\n')[1]], 'a b'],
  ['complete-first-plus-empty', [json('first'), ''], 'first'],
];

for (const [name, parts, expected] of cases) {
  test(name, async () => {
    const provider = createOpenAICompatibleProvider({ endpoint: 'https://unused.invalid/v1', model: 'fake',
      fetchImpl: async () => ({ ok: true, text: async () => JSON.stringify({ choices: [{ message: { content: parts.map((part) => typeof part === 'string' ? { type: 'text', text: part } : part) } }] }) }) });
    const report = await analyzeGrid(snapshot, { provider, now: () => '2026-11-20T00:00:00.000Z' });
    const actual = report.semanticProvider?.summary ?? null;
    assert.equal(actual, expected);
    assert.equal(report.grid.populatedCells, 1);
    console.log(JSON.stringify({ case: name, acceptedSummary: actual, localPreserved: report.grid.populatedCells === 1 }));
  });
}
