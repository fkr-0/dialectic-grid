# DG07 HTTP abort registration race — B1

- OCP: `DIALECTIC-GRID-DG07-FU-B-SIGNAL-REGISTRATION-RACE-20261121-20261121-0ED9ED`
- Parent: `DIALECTIC-GRID-20261121-DG07-HTTP-ABORT-LISTENER-CANCEL-FU-C-20261121-65BBA7`
- Pinned HEAD: `25b4265de3afcd0847f22a4fe389b73e6662857a`
- Scope: host-only, test-only; no production modification, commit, network or deployment.

## Finding

The seven deterministic oracles are **reference-model only**. They exercise a synthetic
abort-aware reader protocol with synchronous abort during listener installation,
reentrant `getReader()`, abort immediately inside `read()`, pre-abort, listener
add/remove balance, hostile rejected cancellation and duplicate cancellation.

The eighth test imports **real pinned application code** from `web/analysis.mjs`.
It verifies that a 503 error response whose `text()` promise ignores abort
remains unresolved after the configured `timeoutMs` has aborted the request signal.
This is an observed gap, not a fixed behavior. The production path calls
`await response.text()` directly; it does not currently expose the reference
reader lifecycle.

## Execution

```text
✔ oracle 1: pre-abort skips listener registration and reader acquisition (3.335783ms)
✔ oracle 2: synchronous abort from addEventListener is observed by post-add check (0.780315ms)
✔ oracle 3: reentrant getReader abort cancels acquired reader only once (0.715317ms)
✔ oracle 4: abort after read issuance rejects and balances listener (0.923867ms)
✔ oracle 5: repeated abort and hostile rejected cancel never duplicate cancellation (0.952707ms)
✔ oracle 6: normal complete read removes listener without cancellation (0.635127ms)
✔ oracle 7: pre-read abort from reader acquisition does not issue read (0.625009ms)
✔ pinned production: timeout does not settle abort-unaware HTTP error body (21.729916ms)
ℹ tests 8
ℹ suites 0
ℹ pass 8
ℹ fail 0
ℹ cancelled 0
ℹ skipped 0
ℹ todo 0
ℹ duration_ms 120.287958
```

The output above is the successful invocation transcript. No efficacy claim is
made for production listener cleanup.

## Open gaps / follow-ups

1. Real production response-reader integration and defensive bounded timeout.
2. Nonstandard signal targets with throwing/reentrant `addEventListener` and listener cleanup.
3. Lock-release and late-resolution behavior with native streams and cancellation.

No patches to production are proposed or applied within this test-only task.
