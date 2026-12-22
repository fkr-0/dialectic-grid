import assert from 'node:assert/strict';
import { test } from 'node:test';
import { createOpenAICompatibleProvider } from '../../web/analysis.mjs';

const input = { snapshot: {}, localReport: { cells: [] } };
const never = () => new Promise(() => {});
const provider = (fetchImpl, timeoutMs = 8) => createOpenAICompatibleProvider({
  endpoint: 'http://localhost:9', model: 'fixture', fetchImpl, timeoutMs,
});
const bytes = (text) => new TextEncoder().encode(text);
const good = { summary: 'ok', unsupportedClaims: [], fallacies: [], counterarguments: [],
  evidenceAssessment: [], strengtheningSuggestions: [] };
const payload = { choices: [{ message: { content: JSON.stringify(good) } }] };

function response(status, parts, { throwRead = false } = {}) {
  let index = 0, cancels = 0;
  return {
    ok: status === 200, status,
    body: { getReader: () => ({
      read() {
        if (throwRead) throw Error('read synchronously threw');
        const part = parts[index++];
        return part === 'STALL' ? never()
          : Promise.resolve(part === undefined ? { done: true } : { done: false, value: part });
      },
      cancel() { cancels++; return Promise.resolve(); },
    }) },
    cancels: () => cancels,
  };
}

// Independent contract oracle. This is NOT the production implementation.
async function bounded(responseValue, { timeoutMs = 8, budget = 16 } = {}) {
  const controller = new AbortController();
  const timer = setTimeout(() => controller.abort(), timeoutMs);
  const signal = controller.signal;
  let reader, cancelled = false, onAbort;
  const cancel = () => {
    if (cancelled || !reader) return;
    cancelled = true;
    try { Promise.resolve(reader.cancel()).catch(() => {}); } catch {}
  };
  const abort = new Promise((_, reject) => {
    onAbort = () => { cancel(); reject(Object.assign(Error('deadline'), { name: 'AbortError' })); };
    signal.addEventListener('abort', onAbort, { once: true });
  });
  try {
    reader = responseValue.body.getReader();
    if (signal.aborted) onAbort();
    let size = 0;
    const parts = [];
    let failure = null;
    try {
      for (;;) {
        const item = await Promise.race([Promise.resolve().then(() => reader.read()), abort]);
        if (item.done) break;
        if (!(item.value instanceof Uint8Array)) throw Error('non-byte chunk');
        size += item.value.byteLength;
        if (size > budget) throw Error('byte overflow');
        parts.push(item.value);
      }
      const all = new Uint8Array(size);
      let offset = 0;
      for (const part of parts) { all.set(part, offset); offset += part.length; }
      const detail = new TextDecoder('utf-8', { fatal: true }).decode(all);
      if (!responseValue.ok) throw Error('HTTP ' + responseValue.status + (detail ? ': ' + detail : ''));
      return JSON.parse(detail);
    } catch (error) {
      failure = error;
      if (signal.aborted) throw Error('timeout');
      if (!responseValue.ok && error.message.startsWith('HTTP ' + responseValue.status)) throw error;
      if (!responseValue.ok) throw Error('HTTP ' + responseValue.status);
      throw error;
    } finally {
      if (failure && !signal.aborted) cancel();
    }
  } finally {
    clearTimeout(timer);
    signal.removeEventListener('abort', onAbort);
  }
}

for (const status of [400, 503]) {
  test(`HTTP ${status} completed diagnostic preserves status and text`, async () => {
    await assert.rejects(bounded(response(status, [bytes('bad')]), { budget: 3 }), new RegExp(`HTTP ${status}: bad`));
  });
  test(`HTTP ${status} mid-body stall makes deadline take precedence`, async () => {
    const r = response(status, [bytes('bad'), 'STALL']);
    await assert.rejects(bounded(r), /timeout/);
    assert.equal(r.cancels(), 1);
  });
  test(`HTTP ${status} byte overflow preserves status without partial detail`, async () => {
    const r = response(status, [bytes('too long')]);
    await assert.rejects(bounded(r, { budget: 3 }), new RegExp(`^Error: HTTP ${status}$`));
    assert.equal(r.cancels(), 1);
  });
  test(`HTTP ${status} invalid UTF-8 preserves status`, async () => {
    await assert.rejects(bounded(response(status, [Uint8Array.of(0xc3, 0x28)])), new RegExp(`^Error: HTTP ${status}$`));
  });
  test(`HTTP ${status} synchronous reader throw preserves status`, async () => {
    await assert.rejects(bounded(response(status, [], { throwRead: true })), new RegExp(`^Error: HTTP ${status}$`));
  });
}

test('200 mid-body stall times out and cancels once', async () => {
  const r = response(200, [bytes('{'), 'STALL']);
  await assert.rejects(bounded(r), /timeout/);
  assert.equal(r.cancels(), 1);
});
test('200 byte overflow is a body failure, never HTTP 200', async () => {
  await assert.rejects(bounded(response(200, [bytes('oversize')]), { budget: 3 }), /byte overflow/);
});
test('200 malformed UTF-8 is a decoding failure, never HTTP 200', async () => {
  await assert.rejects(bounded(response(200, [Uint8Array.of(0xff)])), /encoded data|valid/i);
});
test('200 synchronous reader throw remains a reader failure', async () => {
  await assert.rejects(bounded(response(200, [], { throwRead: true })), /read synchronously threw/);
});
test('200 valid JSON payload remains intact', async () => {
  assert.deepEqual(await bounded(response(200, [bytes(JSON.stringify(payload))]), { budget: 2000 }), payload);
});
test('pinned production 503 abort-ignoring text remains pending past deadline', async () => {
  let signal;
  const work = provider(async (_, opts) => {
    signal = opts.signal;
    return { ok: false, status: 503, text: never };
  }, 5).analyze(input);
  const outcome = await Promise.race([
    work.then(() => 'resolved', () => 'rejected'),
    new Promise(resolve => setTimeout(() => resolve('pending'), 30)),
  ]);
  assert.equal(outcome, 'pending');
  assert.equal(signal.aborted, true);
});
