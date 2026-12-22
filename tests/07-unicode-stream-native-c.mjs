import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import { createOpenAICompatibleProvider } from '../web/analysis.mjs';

const LIMIT = 262144;
const encoder = new TextEncoder();
const decoder = new TextDecoder();
const hash = bytes => createHash('sha256').update(bytes).digest('hex');
const snapshot = { title: 'stream-native-oracle', rows: 1, columns: 1, revision: 0, cells: [{ thesis: '', antithesis: '', synthesis: '' }] };
const localReport = { cells: [], summary: '', totals: {} };
const prefix = encoder.encode('{"choices":[{"message":{"content":"{}"}}],"padding":"');
const suffix = encoder.encode('"}');
const rows = [];
let assertions = 0;
function check(actual, expected, label) { assert.deepEqual(actual, expected, label); assertions++; }
function bytesOf(size, invalid = Uint8Array.of(0xff), malformed = false) {
  const left = malformed ? encoder.encode('{"choices":[{"message":{"content":') : prefix;
  const right = malformed ? encoder.encode('}]}') : suffix;
  const padding = size - left.length - invalid.length - right.length;
  assert.ok(padding >= 0);
  const bytes = new Uint8Array(size);
  bytes.set(left);
  bytes.fill(0x61, left.length, left.length + padding);
  bytes.set(invalid, left.length + padding);
  bytes.set(right, left.length + padding + invalid.length);
  return bytes;
}
function streamingResponse(bytes, mode = 'normal') {
  const log = { pulls: 0, cancels: [], chunks: 0, eof: 0 };
  let offset = 0;
  const stream = new ReadableStream({
    async pull(controller) {
      log.pulls++;
      if (mode === 'reject' && offset >= 23) throw new Error('synthetic pull rejection');
      if (offset === bytes.length) {
        if (mode === 'delayed') await new Promise(resolve => setTimeout(resolve, 15));
        log.eof++;
        controller.close();
        return;
      }
      const width = offset === 0 ? 23 : offset === bytes.length - 2 ? 1 : 8191;
      const next = Math.min(bytes.length, offset + width);
      controller.enqueue(bytes.slice(offset, next));
      log.chunks++;
      offset = next;
    },
    cancel(reason) { log.cancels.push(String(reason)); }
  }, { highWaterMark: 0 });
  return { response: new Response(stream, { headers: { 'Content-Type': 'application/json' } }), log };
}
async function deadline(promise) {
  let timer;
  try {
    return await Promise.race([promise, new Promise((_, reject) => { timer = setTimeout(() => reject(new Error('watchdog timeout')), 1500); })]);
  } finally { clearTimeout(timer); }
}
async function exercise(name, bytes, mode, expectedNative, expectedProvider) {
  const decoded = decoder.decode(bytes);
  const reencoded = encoder.encode(decoded);
  const direct = streamingResponse(bytes, mode);
  let native = 'ok', provider = 'ok';
  try { await deadline(direct.response.json()); } catch (error) { native = error.name + ':' + error.message; }
  const indirect = streamingResponse(bytes, mode);
  try {
    await deadline(createOpenAICompatibleProvider({
      endpoint: 'https://offline.invalid', model: 'oracle', timeoutMs: 1000,
      fetchImpl: async () => indirect.response
    }).analyze({ snapshot, localReport }));
  } catch (error) { provider = error.name + ':' + error.message; }
  check(native === 'ok' ? 'ok' : native.split(':')[0], expectedNative, name + ' native');
  check(provider === 'ok' ? 'ok' : provider.split(':')[0], expectedProvider, name + ' provider');
  check(direct.log.pulls >= direct.log.chunks, true, name + ' pull count');
  check(indirect.log.pulls >= indirect.log.chunks, true, name + ' provider pull count');
  if (mode === 'normal' || mode === 'delayed') {
    check(direct.log.eof, 1, name + ' native EOF');
    check(indirect.log.eof, 1, name + ' provider EOF');
  } else {
    check(direct.log.eof, 0, name + ' rejected native EOF');
    check(indirect.log.eof, 0, name + ' rejected provider EOF');
  }
  rows.push({ name, mode, rawBytes: bytes.length, rawSha256: hash(bytes),
    replacementCount: [...decoded].filter(char => char === '\uFFFD').length,
    reencodedBytes: reencoded.length, reencodedSha256: hash(reencoded),
    strictMeterWouldAccept: bytes.length <= LIMIT, native, provider,
    nativeLog: direct.log, providerLog: indirect.log });
}
for (const size of [262143, 262144, 262145]) {
  await exercise('split-ff-' + size, bytesOf(size), 'normal', 'ok', 'ok');
  await exercise('split-ed-a0-80-' + size, bytesOf(size, Uint8Array.of(0xed, 0xa0, 0x80)), 'normal', 'ok', 'ok');
}
await exercise('delayed-eof-at-cap', bytesOf(LIMIT), 'delayed', 'ok', 'ok');
await exercise('rejected-pull', bytesOf(100), 'reject', 'Error', 'Error');
await exercise('bare-invalid-token', bytesOf(100, Uint8Array.of(0xff), true), 'normal', 'SyntaxError', 'SyntaxError');
check(rows.length, 9, 'nine streamed scenarios');
check(rows.some(row => row.rawBytes > LIMIT && row.provider === 'ok'), true, 'provider accepts over budget');
check(rows.some(row => row.reencodedBytes > LIMIT && row.rawBytes <= LIMIT), true, 'replacement expansion');
console.log(JSON.stringify({ node: process.version, limit: LIMIT, assertions, scenarios: rows.length, rows }, null, 2));
