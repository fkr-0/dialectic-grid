import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import { createOpenAICompatibleProvider } from '../web/analysis.mjs';

// All fixtures are local Responses: no requests escape fetchImpl.
const LIMIT = 262144;
const enc = new TextEncoder();
const dec = new TextDecoder('utf-8');
const sha = data => createHash('sha256').update(data).digest('hex');
const snapshot = { title: 'unicode-byte-oracle', rows: 1, columns: 1, revision: 0,
  cells: [{ thesis: '', antithesis: '', synthesis: '' }] };
const localReport = { cells: [], summary: '', totals: {} };
const prefix = enc.encode('{"choices":[{"message":{"content":"{\\\"ok\\\":true}"}}],"padding":"');
const suffix = enc.encode('"}');
const join = (...arrays) => {
  const result = new Uint8Array(arrays.reduce((n, a) => n + a.length, 0));
  let offset = 0;
  for (const a of arrays) { result.set(a, offset); offset += a.length; }
  return result;
};
const cases = [];
function fixture(target, embedded, position = 'padding') {
  const start = position === 'padding' ? prefix : enc.encode('{"choices":[{"message":{"content":');
  const end = position === 'padding' ? suffix : enc.encode('}]}');
  const pad = target - start.length - embedded.length - end.length;
  assert.ok(pad >= 0, 'fixture must fit budget');
  return join(start, enc.encode('a'.repeat(pad)), embedded, end);
}
async function run(name, body, { expectedParsed, expectedReencoded, expectedProvider } = {}) {
  const decoded = dec.decode(body);
  const reencoded = enc.encode(decoded);
  const units = decoded.length;
  const scalarCount = [...decoded].length;
  const replacementCount = [...decoded].filter(c => c === '\uFFFD').length;
  const checkStream = async () => {
    let count = 0, read = 0, ended = false;
    const reader = new Response(new ReadableStream({
      start(c) {
        // Split across invalid multibyte boundaries, but keep exact raw bytes.
        for (let i = 0; i < body.length; i += 17) c.enqueue(body.subarray(i, i + 17));
        c.close();
      }
    })).body.getReader();
    try {
      for (;;) {
        const r = await reader.read(); read++;
        if (r.done) { ended = true; break; }
        count += r.value.byteLength;
        if (count > LIMIT) { await reader.cancel('budget exceeded'); break; }
      }
    } finally { reader.releaseLock(); }
    return { accepted: ended && count <= LIMIT, count, reads: read, eof: ended };
  };
  const strict = await checkStream();
  let nativeParsed = false, nativeError = null;
  try { await new Response(body, { headers: { 'Content-Type': 'application/json' } }).json(); nativeParsed = true; }
  catch (e) { nativeError = e.name; }
  let providerAccepted = false, providerError = null;
  try {
    await createOpenAICompatibleProvider({
      endpoint: 'https://offline.invalid', model: 'oracle', timeoutMs: 2000,
      fetchImpl: async () => new Response(body, { headers: { 'Content-Type': 'application/json' } })
    }).analyze({ snapshot, localReport });
    providerAccepted = true;
  } catch(e) { providerError = e.name; }
  assert.equal(body.byteLength >= strict.count, true);
  assert.equal(strict.accepted, body.byteLength <= LIMIT, name + ' raw-byte threshold');
  assert.equal(strict.eof, body.byteLength <= LIMIT, name + ' EOF');
  assert.equal(nativeParsed, expectedParsed, name + ' native JSON parse');
  assert.equal(providerAccepted, expectedProvider ?? expectedParsed, name + ' provider');
  if (expectedReencoded !== undefined) assert.equal(reencoded.length, expectedReencoded, name + ' reencoded bytes');
  cases.push({ name, streamBytes: body.length, streamSha256: sha(body),
    decodedUtf16Units: units, decodedScalars: scalarCount, replacementCount,
    reencodedBytes: reencoded.length, reencodedSha256: sha(reencoded),
    strictAccepted: strict.accepted, strictCount: strict.count, strictEof: strict.eof,
    nativeParsed, nativeError, providerAccepted, providerError });
}
// Each malformed byte sequence is inside a JSON string; TextDecoder replaces it.
const invalid = [
  ['lone-ff', Uint8Array.of(0xff)],
  ['truncated-e2', Uint8Array.of(0xe2)],
  ['overlong-c0af', Uint8Array.of(0xc0, 0xaf)],
  ['surrogate-eda080', Uint8Array.of(0xed, 0xa0, 0x80)]
];
for (const [kind, bytes] of invalid) {
  for (const size of [262143, 262144, 262145]) {
    const body = fixture(size, bytes);
    const decoded = dec.decode(body);
    await run(kind + '-' + size, body, { expectedParsed: true,
      expectedReencoded: enc.encode(decoded).length, expectedProvider: true });
  }
}
// Escaped surrogate is valid JSON syntax and does not itself emit malformed UTF-8.
// The native JSON result retains the lone surrogate in JS; TextEncoder replaces it.
const escaped = fixture(262144, enc.encode('\\uD800'));
const parsedEscaped = JSON.parse(dec.decode(escaped));
assert.equal(parsedEscaped.padding.charCodeAt(parsedEscaped.padding.length - 1), 0xD800);
assert.equal(enc.encode(parsedEscaped.padding.at(-1)).length, 3,
  'TextEncoder substitutes an unpaired JS surrogate with U+FFFD');
await run('escaped-lone-surrogate-262144', escaped, { expectedParsed: true, expectedProvider: true,
  expectedReencoded: 262144 });
// Invalid UTF-8 outside a quoted JSON string still has to respect JSON grammar.
const malformedJSON = fixture(262145, Uint8Array.of(0xff), 'bare');
await run('invalid-byte-bare-json-262145', malformedJSON, { expectedParsed: false, expectedProvider: false });
assert.ok(cases.some(r => r.reencodedBytes > LIMIT && r.streamBytes <= LIMIT));
assert.ok(cases.some(r => r.streamBytes > LIMIT && r.providerAccepted));
console.log(JSON.stringify({ node: process.version, limit: LIMIT, cases }, null, 2));
