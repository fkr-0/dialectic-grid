// Run: node docs/release-review/proofs/07-http-unicode-proof.mjs
// No external network: all responses are injected in-memory.
import { createOpenAICompatibleProvider } from '../../../web/analysis.mjs';
const utf8 = (s) => Buffer.byteLength(s, 'utf8');
const metrics = (s) => ({ units: s.length, utf8Bytes: utf8(s), replacement: [...s].filter(x => x === '\uFFFD').length, loneHigh: (s.match(/[\uD800-\uDBFF](?![\uDC00-\uDFFF])/g) || []).length });
async function errorCase(name, response) {
  const provider = createOpenAICompatibleProvider({
    endpoint: 'https://invalid.example', model: 'fake', fetchImpl: async () => response,
  });
  try { await provider.analyze({ snapshot: {}, localReport: { cells: [], totals: {}, summary: '' } }); }
  catch (error) { console.log(JSON.stringify({ name, message: error.message, ...metrics(error.message) })); }
}
await errorCase('astral-boundary', { ok: false, status: 500, text: async () => 'a'.repeat(238) + '😀z' });
await errorCase('large-astral', { ok: false, status: 413, text: async () => '😀'.repeat(200000) });
await errorCase('crlf-controls', { ok: false, status: 422, text: async () => ' \r\n\tfoo\u0000bar\u0007\r\n baz  ' });
await errorCase('text-only', { ok: false, status: 429, text: async () => 'rate limited' });
await errorCase('json-only', { ok: false, status: 429, json: async () => ({ message: 'rate limited' }) });
await errorCase('text-throws', { ok: false, status: 429, text: async () => { throw Error('broken'); } });
const bytes = Uint8Array.of(0x61, 0xf0, 0x9f, 0x98, 0x80, 0x62);
for (const offset of [2, 3, 4, 5]) {
  const decoder = new TextDecoder();
  const result = decoder.decode(bytes.slice(0, offset), { stream: true }) + decoder.decode(bytes.slice(offset));
  console.log(JSON.stringify({ name: 'split-' + offset, result, ...metrics(result) }));
}
for (const bytes of [[0xf0, 0x9f, 0x98], [0xc0, 0xaf], [0xed, 0xa0, 0x80]]) {
  const result = new TextDecoder().decode(Uint8Array.from(bytes));
  console.log(JSON.stringify({ name: 'malformed', inputBytes: bytes.length, result, ...metrics(result) }));
}
