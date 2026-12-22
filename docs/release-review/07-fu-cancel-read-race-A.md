# DG07 cancellation read/abort interleaving oracle — A

Identity: DG07-CANCEL-LIFECYCLE-FU-READ-RACE-20261121-A  
Parent: DIALECTIC-GRID-11-20261121-325465  
Pinned baseline: `25b4265de3afcd0847f22a4fe389b73e6662857a`  
Scope: test/model and report only; `web/analysis.mjs` unchanged.

## Reproduction

```sh
node --test docs/release-review/07-fu-cancel-read-race-A.test.mjs
sha256sum docs/release-review/07-fu-cancel-read-race-A.test.mjs docs/release-review/07-fu-cancel-read-race-A.md
```

The oracle uses controlled promises and synchronous abort injection at the factory, registration/read microtask, pending read, late fulfillment/rejection, and EOF. Eight tests pass.

## Observed behavior and limits

- **Real pinned provider:** `createOpenAICompatibleProvider` invokes `response.json()` for success or `response.text()` for non-OK. It sets an AbortController timeout, but it does **not** race body consumption against timeout or call `response.body.getReader()`. A fake success response whose `json()` ignores abort hangs past the observed `abort` signal. The test resolves the stalled mock afterward; no network calls.
- **Proposed helper model, not production implementation:** abort before factory avoids all effects; abort inside factory cancels once; abort while read hangs rejects without waiting for cancel; late fulfillment/rejection does not resurrect completion; normal EOF removes listener without cancelling.
- **Additional model defect exposed:** abort directly after listener registration but before deferred `reader.read()` still invokes **one unnecessary read** (test asserts that observed current model behavior). Cancellation wins the result, but no-read-after-abort is not guaranteed. This is a model scheduling defect, not evidence of a current production stream-reader defect.
- A synchronous `read()` call may run before caller regains control if no scheduling boundary exists; the modeled queued-microtask boundary is a deliberately instrumentable seam. No claim is made about actual fetch body-reader microtask order.
- Abort reason here is a string for easy identity checks; production should normalize externally visible timeout errors to a stable error class/message.
- The test does not establish transport byte bounds, response-body locking semantics, or browser stream cancellation guarantees. Those require separate integrated oracles.

## Repair pseudocode

```js
async function readBounded(response, signal) {
  if (signal.aborted) throw normalizedAbort();
  const reader = response.body.getReader(); // may itself synchronously trigger abort
  let cancelled = false;
  const cancelOnce = () => {
    if (cancelled) return;
    cancelled = true;
    try { Promise.resolve(reader.cancel()).catch(() => {}); } catch {}
  };
  let rejectAbort;
  const aborted = new Promise((_, reject) => { rejectAbort = reject; });
  const onAbort = () => { cancelOnce(); rejectAbort(normalizedAbort()); };
  signal.addEventListener('abort', onAbort, { once: true });
  try {
    if (signal.aborted) { cancelOnce(); throw normalizedAbort(); }
    while (true) {
      // Check again in the queued invocation to avoid post-abort reader.read().
      const next = await Promise.race([
        Promise.resolve().then(() => {
          if (signal.aborted) throw normalizedAbort();
          return reader.read();
        }),
        aborted,
      ]);
      if (next.done) return;
      // enforce byte cap on raw byteLength, before decoding or retaining
    }
  } finally {
    signal.removeEventListener('abort', onAbort);
    if (signal.aborted) cancelOnce();
  }
}
```

Any integration must ensure the abort promise is observed even if abort fires before the race is wired, catch cancel rejections, and use a finite body limit. The above is illustrative and does not supersede a protocol-specific parser or response fallback.
