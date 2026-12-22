# DG07 HTTP abort listener/cancel lifecycle — independent host-only oracle

- Canonical OCP: `DIALECTIC-GRID-20261121-DG07-HTTP-ABORT-LISTENER-CANCEL-FU-C-20261121-65BBA7`
- Follow-up identity: `DG07-HTTP-ABORT-LISTENER-CANCEL-20261121-B`
- Parent: `DIALECTIC-GRID-DG07-UTF8-INTEGRATION-FU-B-3-20261121-20261121-A09C05`
- Pinned HEAD: `25b4265de3afcd0847f22a4fe389b73e6662857a`
- Owned files: `docs/release-review/dg07-http-abort-listener-cancel-fu-b.test.mjs` and this note.
- Scope: no production modifications, no provider network, no commit/merge/deployment.

## Contract separation

The `boundedRead` function in the test file is a **proposed test-only reference adapter**, not a production implementation. It separately races pending `reader.read()` against an abort/deadline rejection; registers an abort listener and removes it in `finally`; attempts one cancellation without awaiting it; contains throwing/rejecting/hanging `cancel()`; checks the signal before obtaining the reader; caps accumulated bytes. Its short wall-clock timers and watchdog establish bounded settlement in these controlled fixtures, not arbitrary scheduler guarantees. Truncating a multibyte UTF-8 sequence at the byte ceiling may produce replacement characters: this is intentionally **not** a complete UTF-8 policy.

The current `web/analysis.mjs` provider at lines 580–637 passes an AbortSignal to injected fetch, sets a timer to abort the controller, and awaits `response.text()` on HTTP errors or `response.json()` on success. It neither acquires a body reader nor explicitly cancels one, nor races its awaited body processing against the deadline. Therefore, **no general bounded-body settlement / exactly-once reader cancellation / application abort-listener balance claim is made for the app**. The provider internally creates a signal; tests cannot infer any native Fetch internal listener bookkeeping from this reference model.

## Deterministic oracle matrix

| Test | Evidence |
|---|---|
| Pre-aborted signal | zero `getReader`, zero add/remove |
| Pending read + synchronous cancel throw | settles on abort, one cancel, 1/1 listeners |
| Pending read + rejected cancellation promise | settles on abort, one cancel, 1/1 listeners |
| Pending read + never-settling cancellation | settles on abort, one cancel, 1/1 listeners |
| Uncooperative pending read | short deadline, one cancel, 1/1 listeners |
| Chunk resolving after abort | rejected output remains rejected, balanced listeners |
| Normal finite EOF | content returned, zero cancel, balanced listeners |
| Byte ceiling | returns capped bytes and calls cancel once |
| Actual provider error response with abort-unaware `text()` | signal aborts; analysis stays pending until fixture releases body |

Run: `node --test docs/release-review/dg07-http-abort-listener-cancel-fu-b.test.mjs`

### Exact final Node transcript (exit 0)

```text
✔ reference: pre-aborted signal does not acquire reader or register listener (3.247604ms)
✔ reference: pending read + synchronous throw settles and cleans listener (0.594788ms)
✔ reference: pending read + asynchronous reject settles and cleans listener (0.300917ms)
✔ reference: pending read + never-settling cancel settles and cleans listener (0.259832ms)
✔ reference: uncooperative read times out with exactly one cancel (5.536991ms)
✔ reference: late chunk after abort never becomes accepted output (1.268168ms)
✔ reference: completed finite read does not cancel and removes listener (0.681054ms)
✔ reference: byte-budget stop cancels exactly once (0.494777ms)
✔ current app: abort-unaware error text remains pending after timeout (27.636913ms)
ℹ tests 9
ℹ suites 0
ℹ pass 9
ℹ fail 0
ℹ cancelled 0
ℹ skipped 0
ℹ todo 0
ℹ duration_ms 217.113277
```

Test SHA-256: `636dd487688ace11240aa35aab030fde36a52e7a89efc10f5349f042660473ae`.

## Unknowns / limits

- Whether native undici Fetch attaches/removes internal AbortSignal listeners in every Node version: **UNKNOWN**, not observed here.
- Reader `cancel()` may leave upstream I/O/resources allocated if it hangs: bounded *promise settlement* does not establish completed transport teardown.
- Real timer fairness under a blocked event loop and exact deadline ordering on a heavily loaded host: **UNKNOWN**.
- Full UTF-8 decoding policy, network transport end-to-end resource bounds, cloned Response tee retention: outside this isolated oracle.
- Synchronous abort triggered by arbitrary custom EventTarget `addEventListener` or `getReader` reentrancy is allocated to follow-up B1.
- Unhandled rejection instrumentation for hostile thenables is allocated to follow-up B2.
- Native Response success-path stalled JSON / diagnostics integration is allocated to follow-up B3.

## Coordination

Existing cancellation/HTTP sibling files were inspected; this worker owns only the two named review artifacts and the three distinct `agent-prompts/dg07-fu-b-*.md` dispatch briefs. Sibling work was not overwritten. Follow-up owners have separate test paths and independently accountable evidence; dispatch receipt does not imply completed verification.
