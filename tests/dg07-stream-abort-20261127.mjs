import test from 'node:test';
import assert from 'node:assert/strict';
import { createOpenAICompatibleProvider } from '../web/analysis.mjs';

const input = { snapshot: { title: 'fixture', cells: [] }, localReport: { cells: [] } };
const responseBody = JSON.stringify({ choices: [{ message: { content: '{"summary":"ok"}' } }] });

test('DG07: abort-unaware injected body settles at deadline; completed body retains result', async () => {
  const make = text => createOpenAICompatibleProvider({
    endpoint: 'https://example.invalid/v1/chat/completions', model: 'fixture', timeoutMs: 20,
    fetchImpl: async () => ({ ok: true, text }),
  }).analyze(input);

  const timed = await Promise.race([
    make(() => new Promise(() => {})).then(() => 'unexpected success', error => error.message),
    new Promise(resolve => setTimeout(() => resolve('watchdog expired'), 200)),
  ]);
  assert.equal(timed, 'AI endpoint timed out');

  const normal = await make(() => Promise.resolve(responseBody));
  assert.equal(normal.summary, 'ok');
});
