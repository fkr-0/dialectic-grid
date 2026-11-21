import assert from 'node:assert/strict';

const traces = [];
const unhandled = [];
const onUnhandled = (reason) => unhandled.push(String(reason));
process.on('unhandledRejection', onUnhandled);
const tick = () => new Promise(resolve => setImmediate(resolve));

async function scenario(name, setup, act, expected) {
  const events = [];
  let streamController;
  const body = new ReadableStream({
    start(controller) { streamController = controller; events.push('start'); },
    cancel(reason) { events.push('cancel:' + reason); return setup?.cancel?.(events); },
  });
  const reader = body.getReader();
  events.push('read:call');
  const pending = reader.read().then(
    v => { events.push('read:resolve:' + v.done); return { kind: 'resolve', value: v }; },
    e => { events.push('read:reject:' + e.name); return { kind: 'reject', error: e }; },
  );
  await act({ reader, pending, controller: streamController, events, setup });
  await tick();
  assert.deepEqual(events, expected, name);
  assert.equal(reader.locked, undefined); // reader itself has no locked property
  assert.equal(body.locked, false, name + ' must release lock');
  assert.equal(unhandled.length, 0, name + ' unhandledRejection');
  const row = { name, events };
  traces.push(row);
  console.log(JSON.stringify(row));
}

await scenario('sync-cancel', {}, async ({reader,pending,events}) => {
  events.push('cancel:call');
  const cancel = reader.cancel('sync').then(() => events.push('cancel:resolve'));
  await Promise.all([pending,cancel]);
  events.push('release:call'); reader.releaseLock();
}, ['start','read:call','cancel:call','cancel:sync','read:resolve:true','cancel:resolve','release:call']);

let resolveCancel;
await scenario('async-cancel', {cancel: () => new Promise(resolve => { resolveCancel = resolve; })},
  async ({reader,pending,events}) => {
    events.push('cancel:call');
    const cancel = reader.cancel('async').then(() => events.push('cancel:resolve'));
    await pending;
    events.push('cancel:pending');
    assert.equal(typeof resolveCancel,'function');
    resolveCancel();
    await cancel;
    events.push('release:call');reader.releaseLock();
  }, ['start','read:call','cancel:call','cancel:async','read:resolve:true','cancel:pending','cancel:resolve','release:call']);

await scenario('cancel-rejection', {cancel: () => Promise.reject(new Error('cancel-failed'))},
  async ({reader,pending,events}) => {
    events.push('cancel:call');
    const cancel = reader.cancel('reject').then(
      () => events.push('cancel:resolve'),
      e => events.push('cancel:reject:' + e.message));
    await Promise.all([pending,cancel]);
    events.push('release:call');reader.releaseLock();
  }, ['start','read:call','cancel:call','cancel:reject','read:resolve:true','cancel:reject:cancel-failed','release:call']);

await scenario('read-rejection', {}, async ({reader,pending,controller,events}) => {
  events.push('error:call');controller.error(new Error('read-failed'));
  const result = await pending;
  assert.equal(result.kind,'reject');
  events.push('release:call');reader.releaseLock();
}, ['start','read:call','error:call','read:reject:Error','release:call']);

await scenario('release-pending', {}, async ({reader,pending,events}) => {
  events.push('release:call');reader.releaseLock();
  const result = await pending;
  assert.equal(result.kind,'reject');
  assert.equal(result.error.name,'TypeError');
}, ['start','read:call','release:call','read:reject:TypeError']);

await scenario('abort-close', {}, async ({reader,pending,controller,events}) => {
  const abort = new AbortController();
  abort.signal.addEventListener('abort', () => events.push('signal:abort'), {once:true});
  events.push('abort:call');abort.abort();
  events.push('close:call');controller.close();
  const result = await pending;
  assert.equal(result.kind,'resolve');
  events.push('release:call');reader.releaseLock();
}, ['start','read:call','abort:call','signal:abort','close:call','read:resolve:true','release:call']);

await scenario('close-abort', {}, async ({reader,pending,controller,events}) => {
  const abort = new AbortController();
  abort.signal.addEventListener('abort', () => events.push('signal:abort'), {once:true});
  events.push('close:call');controller.close();
  events.push('abort:call');abort.abort();
  await pending;
  events.push('release:call');reader.releaseLock();
}, ['start','read:call','close:call','abort:call','signal:abort','read:resolve:true','release:call']);

await tick();
assert.deepEqual(unhandled, []);
process.off('unhandledRejection', onUnhandled);
console.log('PASS: 7 cases; no unhandledRejection; no retained stream locks');
