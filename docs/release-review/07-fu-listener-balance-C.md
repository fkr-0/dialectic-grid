# DG07 cancellation listener-balance C (pinned baseline)

- OCP: `DIALECTIC-GRID-DG07-CANCEL-LIFECYCLE-FU-C-LISTENER-BALANCE-20261121-DB6132`
- Parent: `DIALECTIC-GRID-11-20261121-325465`
- HEAD: `25b4265de3afcd0847f22a4fe389b73e6662857a`
- Scope: `web/analysis.mjs` read-only; this note and `07-fu-listener-balance-C.test.mjs` only.
- Command: `node --test docs/release-review/07-fu-listener-balance-C.test.mjs` — **5/5 PASS** (offline mocked fetch).
- SHA-256 test: `f6b64f63424a7424fa771a9e5cc1a469fea563ca2c502661b1a6b70240d19a6d`.

## Findings

`createOpenAICompatibleProvider().analyze()` constructs a fresh `AbortController` per request and passes its signal to `fetchImpl`, but registers **zero application-owned listeners**. It clears its timeout in `finally`. Thus the application listener balance is 0 additions / 0 removals, including success, HTTP 503 (successful or rejected `text()`), rejected `json()`, rejected fetch, and concurrent calls.

The instrumentation wraps each signal's `addEventListener`/`removeEventListener`, logs handler identity and active sets, and uses an **explicit synthetic transport-layer listener** to show accounting is attributable to the consumer. This is not a measurement of Node native fetch internals: injected `fetchImpl` is the seam, and different platform fetch implementations may retain and clean up their own listeners. Synthetic success/error/concurrent transports detach 1/1 with zero active listeners.

A synthetic timeout transport whose abort callback rejects fetch but deliberately does not detach records **1 add, 0 remove, 1 active**; this proves that signal listeners owned by a transport cannot be cleaned up by the provider and illustrates why blindly asserting global add/remove balance would misattribute a native transport responsibility. A self-cleaning fetch transport should remove the listener; the current test does not assert a real native-fetch leak.

### Important cancellation limitation

`controller.abort()` alone does **not** guarantee bounded completion if an injected fetch ignores its signal, or if a returned `response.json()`/`response.text()` never resolves. The positive timeout scenario deliberately implements abort-aware rejection. The baseline has no application-level `Promise.race` deadline around fetch/body parsing and no explicit reader cancellation. This is distinct from listener-count correctness.

## Acceptance criteria for a future implementation

1. Every application-owned `abort` listener, if introduced, is removed on success, HTTP errors, parse failures, fetch rejection, timeout and concurrent requests, with equal per-signal add/remove counts and no active handler.
2. Transport/native fetch listeners are counted separately (or attributed by stack/explicit wrapper); never assert that native internal listener count is an application leak.
3. Abort before fetch fulfillment and abort during body consumption settle within a bounded deadline even if `read()`/`cancel()` hang or reject; cancellation is exactly once, without unhandled rejections.
4. Preserve error taxonomy, JSON-only compatibility and no external provider calls in tests.
5. Run this test together with sibling `07-fu-utf8-cancel-lifecycle.test.mjs` and future integration oracle after source changes.

## Evidence boundaries

No production source was edited. No live HTTP request, vendor API, camera or device operation was used. This test proves the *current injected-fetch seam*; it cannot prove undici/native-fetch resource cleanup or stream lifecycle under a future reader implementation.
