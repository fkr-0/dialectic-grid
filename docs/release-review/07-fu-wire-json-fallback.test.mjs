import assert from 'node:assert/strict';
import { createOpenAICompatibleProvider } from '../../web/analysis.mjs';

const CAP = 256 * 1024;
const content = '{}';
const envelope = (extra = {}) => ({ choices: [{ message: { content } }], ...extra });
const run = async (value) => {
  const provider = createOpenAICompatibleProvider({
    endpoint: 'https://example.invalid/v1', model: 'fixture',
    fetchImpl: async () => ({ ok: true, json: async () => value }),
  });
  try {
    return { outcome: 'accepted', value: await provider.analyze({ snapshot: {}, localReport: {summary:'', totals:{}, cells:[]} }) };
  } catch (e) { return { outcome: 'rejected', message: e.message }; }
};

const cases = [
  ['small-object', envelope()],
  ['large-multibyte-ignored-field', envelope({ padding: '😀'.repeat(90_000) })],
  ['large-ascii-ignored-field', envelope({ padding: 'x'.repeat(CAP) })],
  ['array-top-level', [envelope()]],
  ['null-top-level', null],
  ['missing-choices', {}],
  ['nonserializable-bigint', envelope({ padding: 1n })],
  ['nonserializable-cycle', (()=> {const e=envelope(); e.self=e; return e;})()],
  ['undefined-root', undefined],
  ['tojson-shrinks-large-object', (()=> {const e=envelope(); e.padding='x'.repeat(CAP); e.toJSON=()=>envelope(); return e;})()],
  ['nonfinite-number', envelope({ padding: Infinity })],
];
for (const [name, value] of cases) {
  let serialized, units, utf8;
  try { serialized = JSON.stringify(value); units = serialized?.length; utf8 = serialized === undefined ? null : Buffer.byteLength(serialized, 'utf8'); }
  catch { units = null; utf8 = null; }
  const result = await run(value);
  console.log(JSON.stringify({name, units, utf8, ...result}));
  if (name === 'large-multibyte-ignored-field') { assert.equal(result.outcome, 'accepted'); assert.ok(utf8 > CAP); assert.ok(units < CAP); }
  if (name === 'large-ascii-ignored-field') assert.equal(result.outcome, 'rejected');
  if (name === 'tojson-shrinks-large-object') assert.equal(result.outcome, 'accepted');
}
