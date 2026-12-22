import assert from 'node:assert/strict';
import { test } from 'node:test';
import { pathToFileURL } from 'node:url';
const modulePath = process.env.DG_ANALYSIS_MODULE ?? new URL('../../web/analysis.mjs', import.meta.url).pathname;
const { analyzeGrid, createOpenAICompatibleProvider } = await import(pathToFileURL(modulePath).href);
const semantic = { summary: 'Valid advisory summary', unsupportedClaims: [], fallacies: [], counterarguments: [], evidenceAssessment: [], strengtheningSuggestions: [] };
const content = JSON.stringify(semantic);
const valid = { message: { role: 'assistant', content }, finish_reason: 'stop' };
const cases = [
  ['ordinary', { choices: [valid] }, true],
  ['role missing', { choices: [{ message: { content } }] }, true],
  ['role user', { choices: [{ message: { role: 'user', content } }] }, true],
  ['role tool', { choices: [{ message: { role: 'tool', content } }] }, true],
  ['finish length', { choices: [{ ...valid, finish_reason: 'length' }] }, true],
  ['finish tool_calls', { choices: [{ ...valid, finish_reason: 'tool_calls' }] }, true],
  ['tool calls with text', { choices: [{ message: { role: 'assistant', content, tool_calls: [{ id: '1' }] } }] }, true],
  ['refusal with text', { choices: [{ message: { role: 'assistant', content, refusal: 'blocked' } }] }, true],
  ['extra keys', { choices: [{ ...valid, other: 1 }], other: 2 }, true],
  ['empty choices', { choices: [] }, false],
  ['absent choices', {}, false],
  ['choices null', { choices: null }, false],
  ['null first choice', { choices: [null] }, false],
  ['null message', { choices: [{ message: null }] }, false],
  ['delta only', { choices: [{ delta: { role: 'assistant', content } }] }, false],
  ['null content', { choices: [{ message: { role: 'assistant', content: null } }] }, false],
  ['absent content', { choices: [{ message: { role: 'assistant' } }] }, false],
  ['empty content', { choices: [{ message: { role: 'assistant', content: '' } }] }, false],
  ['bad first good second', { choices: [{ message: null }, valid] }, false],
  ['object pretending choices', { choices: { 0: valid } }, true],
];
for (const [name, envelope, accepted] of cases) test(name, async () => {
  let calls = 0;
  const provider = createOpenAICompatibleProvider({ endpoint: 'https://model.invalid/v1', model: 'fake',
    fetchImpl: async () => { calls++; return { ok: true, text: async () => JSON.stringify(envelope), json: async () => envelope }; } });
  const snapshot = { title: 'Choice grammar', rows: 1, columns: 1, revision: 1,
    cells: [{ thesis: 'An unverified claim may need evidence.', antithesis: '', synthesis: '' }] };
  const baseline = await analyzeGrid(snapshot);
  const implementation = modulePath.includes('choice-grammar-impl');
  if (!accepted && !implementation) {
    await assert.rejects(() => analyzeGrid(snapshot, { provider }));
    assert.equal(calls, 1);
    return;
  }
  const result = await analyzeGrid(snapshot, { provider });
  assert.equal(calls, 1);
  assert.deepEqual(result.cells, baseline.cells);
  assert.deepEqual(result.totals, baseline.totals);
  assert.equal(result.semanticProvider?.summary === semantic.summary, accepted);
  if (!accepted) assert.equal(result.semanticProvider, null);
});
