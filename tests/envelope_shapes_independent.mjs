import { test } from 'node:test';
import assert from 'node:assert/strict';
import { analyzeGrid, createOpenAICompatibleProvider } from '../web/analysis.mjs';

const snapshot = { title: 'Boundary probe', rows: 1, columns: 1, revision: 4,
  cells: [{ thesis: 'Everyone should comply.', antithesis: 'Evidence is limited.', synthesis: '' }] };
const advisory = { summary: 'valid advisory', unsupportedClaims: [], fallacies: [],
  counterarguments: [], evidenceAssessment: [], strengtheningSuggestions: [] };
const wire = (content) => JSON.stringify({ choices: [{ message: { content } }] });

async function run(makeResponse) {
  const provider = createOpenAICompatibleProvider({ endpoint: 'https://example.invalid/v1', model: 'mock',
    fetchImpl: async () => makeResponse() });
  return analyzeGrid(snapshot, { provider, now: () => 'fixed' });
}
function local(report) {
  assert.equal(report.engine.mode, 'local');
  assert.equal(report.semanticProvider, null);
  assert.match(report.providerError, /local results preserved/);
  assert.equal(report.grid.revision, 4);
  assert.ok(report.cells[0].fallacies.length > 0);
  assert.doesNotMatch(JSON.stringify(report), /PRIVATE_ERROR_PAYLOAD/);
}

test('malformed outer JSON and invalid nested text cause sanitized fallback', async () => {
  for (const raw of ['{', wire([{ type: 'text', text: { value: JSON.stringify(advisory) } }]),
    wire([{ type: 'text', text: { value: 'PRIVATE_ERROR_PAYLOAD' } }])]) {
    local(await run(() => ({ ok: true, status: 200, text: async () => raw })));
  }
});
test('direct text-parts concatenate, nested content-parts do not', async () => {
  const valid = await run(() => ({ ok: true, status: 200,
    text: async () => wire([{ type: 'text', text: JSON.stringify(advisory) }]) }));
  assert.equal(valid.engine.mode, 'hybrid-api');
  local(await run(() => ({ ok: true, status: 200,
    text: async () => wire([{ type: 'text', text: { value: JSON.stringify(advisory) } }]) })));
});
test('json-only compatibility and oversized JSON-only response', async () => {
  const good = await run(() => ({ ok: true, status: 200, json: async () => JSON.parse(wire(JSON.stringify(advisory))) }));
  assert.equal(good.engine.mode, 'hybrid-api');
  local(await run(() => ({ ok: true, status: 200, json: async () => ({
    choices: [{ message: { content: 'x'.repeat(300000) } }] }) })));
});
test('huge HTTP error body is consumed before fallback, not surfaced', async () => {
  let bytesRead = 0;
  const report = await run(() => ({ ok: false, status: 502,
    text: async () => { bytesRead = 8 * 1024 * 1024; return 'PRIVATE_ERROR_PAYLOAD'.repeat(400000); } }));
  local(report);
  assert.equal(bytesRead, 8 * 1024 * 1024);
});
test('Unicode surrogate edge cases preserve local analysis', async () => {
  for (const summary of ['\ud800', '\udc00', '😀', '\ud800z']) {
    const report = await run(() => ({ ok: true, status: 200,
      text: async () => wire(JSON.stringify({ ...advisory, summary })) }));
    assert.equal(report.engine.mode, 'hybrid-api');
    assert.equal(report.semanticProvider.summary, summary);
    assert.equal(report.grid.revision, 4);
  }
});
