import { test } from 'node:test';
import assert from 'node:assert/strict';
import { analyzeGrid, createOpenAICompatibleProvider } from '../web/analysis.mjs';

const snapshot = { title: 'Dual accessor', rows: 1, columns: 1, revision: 0,
  cells: [{ thesis: 'Everyone agrees.', antithesis: 'Not everyone.', synthesis: '' }] };
const advisory = { summary: 'Safe remote advisory', unsupportedClaims: [], fallacies: [],
  counterarguments: [], evidenceAssessment: [], strengtheningSuggestions: [] };
const envelope = (content) => ({ choices: [{ message: { content } }] });

async function probe({ status = 200, text, json, headers }) {
  let fetchCalls = 0, textCalls = 0, jsonCalls = 0;
  const transport = { ok: status === 200, status, headers,
    ...(text === undefined ? {} : { text: async () => { textCalls++; return text; } }),
    ...(json === undefined ? {} : { json: async () => { jsonCalls++; return json; } }),
  };
  const provider = createOpenAICompatibleProvider({ endpoint: 'https://example.invalid/v1',
    model: 'fixture', fetchImpl: async () => { fetchCalls++; return transport; } });
  const report = await analyzeGrid(snapshot, { provider, now: () => 'fixed' });
  assert.equal(fetchCalls, 1);
  assert.ok(textCalls <= 1 && jsonCalls <= 1, 'accessors must not be called twice');
  return { report, textCalls, jsonCalls };
}

function assertLocal(report) {
  assert.equal(report.engine.mode, 'local');
  assert.equal(report.semanticProvider, null);
  assert.match(report.providerError, /local results preserved/);
  assert.equal(report.grid.revision, snapshot.revision);
  assert.equal(report.cells.length, 1);
}

test('dual accessor: text has priority on success, even if json is valid', async () => {
  for (const body of ['not json', 'x'.repeat(262145), JSON.stringify(envelope('{bad'))]) {
    const { report, textCalls, jsonCalls } = await probe({ text: body, json: envelope(JSON.stringify(advisory)) });
    assertLocal(report);
    assert.equal(textCalls, 1);
    assert.equal(jsonCalls, 0);
  }
});

test('dual accessor: valid text wins over contradictory json', async () => {
  const { report, textCalls, jsonCalls } = await probe({
    text: JSON.stringify(envelope(JSON.stringify(advisory))), json: { invalid: true },
  });
  assert.equal(report.engine.mode, 'hybrid-api');
  assert.equal(report.semanticProvider.summary, advisory.summary);
  assert.deepEqual([textCalls, jsonCalls], [1, 0]);
});

test('json-only: nested content succeeds; null object fails locally', async () => {
  const valid = await probe({ json: envelope([{ text: JSON.stringify(advisory) }]) });
  assert.equal(valid.report.engine.mode, 'hybrid-api');
  assert.deepEqual([valid.textCalls, valid.jsonCalls], [0, 1]);
  const absent = await probe({ json: null });
  assertLocal(absent.report);
  assert.deepEqual([absent.textCalls, absent.jsonCalls], [0, 1]);
});

test('Content-Length mismatches do not gate text or json adapters', async () => {
  const headers = { get: (name) => name.toLowerCase() === 'content-length' ? '1' : null };
  const good = await probe({ headers, text: JSON.stringify(envelope(JSON.stringify(advisory))), json: null });
  assert.equal(good.report.engine.mode, 'hybrid-api');
  assert.deepEqual([good.textCalls, good.jsonCalls], [1, 0]);
  const oversized = await probe({ headers: { get: () => '0' }, json: envelope('x'.repeat(262145)) });
  assertLocal(oversized.report);
  assert.deepEqual([oversized.textCalls, oversized.jsonCalls], [0, 1]);
});

test('non-OK dual accessor uses text once only; local fallback redacts details', async () => {
  const { report, textCalls, jsonCalls } = await probe({ status: 502,
    text: 'private diagnostic token', json: envelope(JSON.stringify(advisory)) });
  assertLocal(report);
  assert.deepEqual([textCalls, jsonCalls], [1, 0]);
  assert.doesNotMatch(JSON.stringify(report), /private diagnostic token/);
});
