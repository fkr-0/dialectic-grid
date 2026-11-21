# DG07 — streaming timeout and cancellation race oracle

- OCP task: `DIALECTIC-GRID-20261121-DG07-STREAM-TIMEOUT-RACE-09ECB3-20261121-32AB38`
- Dispatch attempt: `c6effba4829e410087215995bc49fac7`
- Parent: `DIALECTIC-GRID-20261120-DG07-JSON-STREAM-SEAM-20261120-09ECB3`
- Pinned candidate: `7f07e440acdb1cd5dc9b975ec1f69b23424e27e5`
- Candidate module SHA-256: `3a2ac5de0c09c6eff436cbce2c9cb14a33b636e84c15d2dc3fa3517054ec57e9`
- Baseline module SHA-256 (`25b4265de3afcd0847f22a4fe389b73e6662857a`): `9d6b96d5474416766125f3b5e5e25a5873a73a0c125e8086223b1c60afc5466c`
- Parent archived fixture SHA-256: `626792d7697e93615e48fe8b8b885a489253f0031a39f1bda1aa7efe6e7d34a3`
- Runtime: Node `v26.13.1`

## Provenance and scope

The requested parent report and its dedicated fixture are **not present in the pinned candidate tree**. Their exact contents were recoverable from read-only Git object `01eca80907ecc4f7e393e0fa795d1e971f51b856` (`ws-bridge review current snapshot`), which added both `docs/release-review/07-fu-json-stream-seam.md` and `docs/release-review/07-fu-json-stream-seam.test.mjs`. The report and test were read from that archived commit; the candidate worktree remained pinned and clean before this task's two new files.

The archived seam report identifies the existing provider timeout and unbounded body-read behavior. This follow-up owns only this report and `tests/07-fu-stream-timeout-race.mjs`. It does not change production source or shared/sibling test or report files. All probes use synthetic host-local fetch/stream objects; no provider or network is contacted.

## Candidate control flow

Pinned `web/analysis.mjs:607-648`:

| Lines | Observed behavior | Consequence |
|---|---|---|
| 607-608 | Create an internal `AbortController`; timer only calls `controller.abort()` | Signalling abort is not itself a settlement race |
| 612-628 | Await `fetchImpl(..., { signal })` directly | A fetch implementation that ignores abort can keep `analyze()` pending |
| 629-636 | For non-OK status, await `response.text()` inside diagnostic path | Error-body read is also outside a settlement race |
| 638-642 | For OK status, await `text()` or fallback `json()`, then parse | Body consumption is not independently deadline-bounded |
| 643-648 | Map any error named `AbortError`; clear timer in `finally` | A late rejection can be the eventual settlement; caller cancellation is not an input |

The existing provider signature destructures only `snapshot` and `localReport`; passing `signal` is ignored. Thus current callers cannot cancel via this method's options object. The internal timeout controller is not a caller signal.

## Host-only race measurements

Command: `node --test tests/07-fu-stream-timeout-race.mjs`

| Case | Synthetic setup | Result |
|---|---|---|
| Never-settling fetch ignores abort | `fetchImpl` returns a permanently pending promise; configured timeout 8 ms | Internal signal becomes aborted, but provider promise is still pending at 45 ms |
| Deadline control | Same never-settling promise raced against a test-only 8 ms deadline | Settles by timeout (asserted under 35 ms); demonstrates the missing independent settlement mechanism |
| Late fetch rejection | Fetch rejects at about 38 ms, configured timeout 8 ms | Provider settles only on the late rejection, not at timeout; original late error propagates |
| Late rejection after a deadline race | Test-only race times out at 6 ms; losing fetch rejects at 25 ms | No `unhandledRejection`; `Promise.race` attaches rejection handlers to losing input |
| Caller cancellation | Pass a caller signal, abort it while fetch is pending, then resolve fetch | Caller signal is aborted, internal signal remains un-aborted, and the provider succeeds; caller cancellation is ignored |
| Never-settling read and cancel | Native `ReadableStream` source has a permanently pending `pull()` and a `cancel()` promise that never resolves | Prototype cleanup that awaits `cancel()` stays pending and leaves `stream.locked === true` |
| Detached cancel + lock release | Same source; attach a catch to cancellation without awaiting it, then call `releaseLock()` synchronously | Read operation rejects with AbortError; cancel is invoked; stream is unlocked despite pending cancellation |
| Late read rejection | Underlying read promise rejects after abort has already won `Promise.race` | No `unhandledRejection` when the losing promise was raced/handled |
| Late cancel rejection | Detached cancel rejects later | No `unhandledRejection` when rejection handler is attached immediately |

The never-settling `cancel()` oracle specifically exposes a cleanup leak in the archived prototype: its `finally` awaits cancellation and never reaches a lock-release call. This test fixture is a characterization of that proposed prototype pattern, not a claim that the candidate's current `text()` implementation already owns a reader. The detached-cancel test is a narrow alternative showing that prompt settlement and stream unlock do not require waiting for source cancellation.

The tests use short deadlines and a bounded observation window; observed timings are test-host measurements, not real-world latency guarantees.

## Integration design — proposal only

1. Build one explicit deadline/cancellation context for the entire request: fetch, non-OK diagnostic body handling, each body `read()`, decode and parse. A timer that only aborts the signal does not enforce the caller-visible deadline. Race every potentially uncooperative await against the same settlement promise.
2. Compose timeout and caller cancellation as separate causes. Forward the caller's signal to the internal request/reader path, but preserve a distinct timeout error/reason so a pre-deadline caller abort is not mislabeled as timeout. Make the selected settlement cause immutable and one-shot.
3. Attach fulfillment and rejection reactions to every operation at the moment it is started, before racing it. This ensures late rejection is consumed after timeout wins. When a fetch resolves after timeout, arrange cleanup of any late response body without delaying the already-settled caller; test both late resolve and late reject.
4. For a stream reader, stop further reads immediately after timeout/abort/byte overflow. Request `reader.cancel(reason)` but do **not** await it on the critical settlement path. Attach a rejection handler immediately (including protection against a synchronous throw), and call `reader.releaseLock()` synchronously in `finally` when the reader is no longer being used. Guard against double cleanup and release only the lock owned by this operation.
5. Remove abort listeners and clear timers in every terminal path. A signal listener per pending read must be removed when either side wins; avoid listener accumulation when the stream yields many chunks. Late read/cancel failures must be consumed but must not overwrite the already-selected timeout/cancellation result.
6. Keep the parent seam's independent wire-byte contract: count actual `Uint8Array.byteLength` before retaining chunks, treat `Content-Length` only as an optional early hint, enforce the cap on actual bytes, then perform fatal UTF-8 decoding once. The timeout/cancellation race is orthogonal to byte counting and must not regress it.
7. Apply the same bounded policy to non-OK bodies; simplest safe diagnostic may omit body text altogether and report status only. Never let error formatting consume an unbounded or uncooperative body.

No source fix is implemented or authorized in this task. These points are integration requirements for a later production owner.

## Verification

- `node --test tests/07-fu-stream-timeout-race.mjs`: **9/9 passed** (final run recorded below).
- `node --test tests/web_analysis_release.mjs`: **5/5 passed**.
- `git diff --check`: exit 0.
- No live endpoint, browser, network, CI, deployment, hardware or original checkout operation.

## Bounded follow-ups

1. Independently verify that successful and non-OK response bodies share one absolute deadline, including a fetch that resolves after timeout and a late body stream that must be cancelled without delaying the caller.
2. Independently verify concurrent calls on one provider instance do not cross-wire timeout/caller signals, cleanup state, or late response ownership.
3. Independently inspect the UI/application call path for caller cancellation lifecycle (navigation/unmount/retry), without editing app files or duplicating provider-reader tests.

All three follow-ups are separate from this report/test ownership. Their canonical dispatch and prompt/task receipts are recorded in the parent checkpoint when confirmed. Hardware and all external execution remain out of scope.
