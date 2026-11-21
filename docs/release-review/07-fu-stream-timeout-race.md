# DG07 streaming timeout/cancellation race oracle

- Canonical task: `DIALECTIC-GRID-20261121-DG07-STREAM-TIMEOUT-RACE-09ECB3-20261121-32AB38`.
- Pinned HEAD: `7f07e440acdb1cd5dc9b975ec1f69b23424e27e5` in an isolated managed worktree.
- Evidence gap: `docs/release-review/07-fu-json-stream-seam.md` and its dedicated Node fixture are **absent** from this pinned tree. The tests target the actual `web/analysis.mjs` provider; no later streaming implementation is presumed.

## Findings

1. The timeout calls `AbortController.abort()` but never settles an abort-ignoring `fetchImpl` promise. Its `await fetchImpl()` remains pending indefinitely; `finally` cannot execute until transport settlement.
2. An `ok` response whose `text()` never settles also stalls indefinitely. The timeout aborts the request but cannot force the injected body promise to settle.
3. A late rejection from `fetchImpl` is consumed by the existing `await`/catch; it is not an unhandled rejection in this scenario. This is not proof for future detached `reader.read()`/`cancel()` promises.
4. The pinned implementation has no `getReader`, `cancel`, `releaseLock`, or external caller signal. Therefore a never-settling `cancel()`, cancellation race, and lock-release oracle cannot be measured against the current production shape; they are explicit streaming-seam acceptance requirements.

Run: `node --test tests/07-stream-timeout-race.test.mjs`. The intentionally pending promises are bounded by the *test* observer, not by the production provider. An assertion of `pending` documents a reproducible failure of bounded settlement.

## Narrow integration design (proposal only)

- Accept `signal` from the caller and combine it with a deadline signal; reject with a stable timeout/caller-cancel reason. Race **each** awaited fetch/read/body fallback against a deadline promise that actually rejects, not merely an `abort()` side effect.
- Attach rejection handlers to all losing promises. Ensure the timer and abort listeners are cleared in all exits, including successful reads and parse errors.
- Use a reader only while lock-owned; call `reader.cancel(reason)` on early termination as *best-effort*, never await an untrusted cancel promise on the critical return path. Attach `.catch(() => {})` to cancel completion. Call `reader.releaseLock()` synchronously in `finally`, handling any thrown release error without obscuring the primary timeout error.
- Track whether an in-flight `read()` keeps the reader locked despite `releaseLock()`, and document the platform limitations; observable bounded consumer settlement is not equivalent to transport resource reclamation.
- For error response bodies and `json()`-only transports, subject body retrieval to the same deadline, byte cap, and cancellation semantics. Preserve local-analysis fallback behavior.

## Independent follow-up ownership

1. `DG07-TIMEOUT-FU-READ-LOCK-ORACLE`: own a unique fixture, verify `read()` pending + rejecting/never-settling `cancel()` + `releaseLock()` with injected web streams, count dangling locks and unhandled rejections; no production edits.
2. `DG07-TIMEOUT-FU-CALLER-SIGNAL`: own a distinct fixture, verify pre-aborted, mid-fetch, mid-read and simultaneous timeout/caller cancel precedence, listener cleanup and bounded settlement; no production edits.
3. `DG07-TIMEOUT-FU-ERROR-BODY`: own a distinct fixture, adversarial HTTP error `text()` and json-only responses, late rejections and byte caps, with exact expected compatibility fallback; no production edits.

Each follow-up must inspect the pinned source and its own claims, deliver a SHA-pinned report with Node test output, preserve unrelated changes, and report UNKNOWN where a future streaming seam is absent. No network, deployment, hardware, merge or push.
