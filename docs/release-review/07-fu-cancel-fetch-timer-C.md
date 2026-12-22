# DG07 fetch timeout scheduling and cleanup oracle — C

- OCP: `DIALECTIC-GRID-07-FU-CANCEL-ERRORS-B-FETCH-TIMER-20261121-20261121-AA7111`
- Follow-up: `DG07-CANCEL-FETCH-TIMER-20261121-C`
- Parent: `DIALECTIC-GRID-07-FU-CANCEL-ERRORS-B-FETCH-20261121-B5C647`
- Baseline: `25b4265de3afcd0847f22a4fe389b73e6662857a` (verified HEAD)
- Owned files: this Markdown and `07-fu-cancel-fetch-timer-C.test.mjs`.
- No production edits, network requests, live providers, transport teardown assertions, or hardware access.

## What the test establishes

The pinned `web/analysis.mjs` provider does not validate `timeoutMs`: it forwards the value to `setTimeout` and subsequently aborts its controller. For zero, negative, null, false, numeric-string zero, nonnumeric string and fractional delay, Node scheduled an eventual callback. Negative and NaN values produced native Node `TimeoutNegativeWarning` and `TimeoutNaNWarning`, respectively; this is runtime-specific, not a cross-runtime validation contract. `0` did not abort synchronously inside the initial `fetchImpl` call.

After its signal was aborted, pinned `analyze()` stayed pending on a deliberately abort-insensitive `json()`. When that promise was resolved later, it returned parsed `{"summary":"late success"}` and only then cleared the already-fired timer. Likewise, a delayed fetch resolving to HTTP 409 after timeout produced `AI endpoint failed with HTTP 409: conflict`, not a timeout error. Early success, early fetch rejection and early HTTP status rejection each cleared the timer before it fired.

A separately written candidate *model* races the mocked fetch and JSON/text operations against controller abort, removes its listener, and clears the timer in `finally`. It rejected timed-out late JSON and late status while handling late completions without unhandled rejection. This model is not a deployed code change and does not prove network cancellation or body/resource reclamation. The candidate success return intentionally uses the raw response payload, whereas pinned success parses assistant content, so only lifecycle/outcome timing is compared.

## Exact test invocation and bounded transcript

`node --test docs/release-review/07-fu-cancel-fetch-timer-C.test.mjs`

- Exit: 0; **26 tests passed, 0 failed, 0 skipped**, 2.36 s observed.
- Matrix: eight unusual timeout values × pinned/candidate (16), and five settlement conditions × pinned/candidate (10).
- Condition records: schedule/fire/clear order, signal state, result before and after late release, parsed/rejected outcome, and captured child-process unhandled rejection array.
- All 26 cases have separate Node child processes and 1200 ms kill watchdogs; no watchdog expiration and zero observed `unhandledRejection` events. Expected Node timer warnings were accepted only for negative/NaN cases.
- Early success, immediate fetch error and immediate HTTP 409: one `clearTimeout`, no timer callback. Late JSON/status: exactly one timer callback, exactly one clear.
- Pinned late JSON: `schedule → fetch → json → fire → release-late → clear`.
- Candidate late JSON: `schedule → fetch → json → fire → clear → release-late`.
- Pinned late HTTP status: fetch promise released after fire, then text consumed and HTTP 409 emitted. Candidate: timeout settled before the late status was released.

An initial test run failed six assertions due to *expected* Node stderr warnings for negative/NaN timer arguments. Assertions were corrected to recognize those exact warning classes while independently rejecting unhandled-rejection warnings. Final rerun passed.

## Gaps and limits

- Real browser timer coercion, throttling, timer precision and network/stream teardown: **UNKNOWN**.
- Values outside the explicit matrix (e.g. `Infinity`, `BigInt`, complex objects, very large delays): **UNKNOWN**.
- The candidate does not reproduce production JSON extraction semantics; no parity claim on returned object shape.
- Timing order is forced by a 25 ms observation window and a 12 ms deadline; no claim of general wall-clock precision.
- SHA-256 is obtained separately using `sha256sum` after final write.
- Independent OCP workers' results remain separate; a dispatch receipt is not a reviewed result.

## Three narrow follow-up candidates — dispatch status

The current task restricts writes to exactly two files. The installed canonical OCP tools expose catalog lookup, task creation and dispatch but **no catalog registration from inline prompt text**. Creating three additional runnable prompt files would violate the explicit path-ownership boundary. Consequently **no three child dispatches are claimed here**. The following are structured follow-up scopes for a coordinator to materialize into three unique catalog prompts; they must include the full recursive delegation contract from the parent task verbatim.

1. **DG07-TIMER-C-COERCION-D-20261121** — Own only new `docs/release-review/07-fu-timer-coercion-D.test.mjs` and matching `.md`. Test native timer behavior of Infinity, NaN, large out-of-range numbers, BigInt, getters with side effects, and Symbol; compare production and independent candidate failure/cleanup ordering. Fake fetch, child isolation, watchdog, stderr/exception classification, SHA256, transcript; no source edits. Acceptance: distinguish synchronous scheduling throws from scheduled callbacks and mark runtime dependence.
2. **DG07-TIMER-C-MICROTASK-E-20261121** — Own only new `docs/release-review/07-fu-timer-microtask-E.test.mjs` and matching `.md`. Explore microtask vs timeout order at zero delay including immediately resolved/rejected fetch, status getter, and JSON thenables, comparing pinned with candidate. Fake fetch, deterministic barriers, 1200 ms child watchdog, no unhandled rejection, SHA256, transcript; no source edits. Acceptance: falsify any unconditional claim that timeout=0 always wins.
3. **DG07-TIMER-C-CLEANUP-F-20261121** — Own only new `docs/release-review/07-fu-timer-cleanup-F.test.mjs` and matching `.md`. Verify synchronous failures while establishing the deadline (timer callback throwing, controller constructor failure, timer scheduling failure), then after success/failure inspect exact clearTimeout count and no retained listener in a reference candidate. Fake fetch only, no production changes or live providers, watchdog, SHA256, transcript. Acceptance: report where baseline finally is or is not entered and distinguish cleanup from transport teardown.

Each prompt must repeat *both* the parent's MANDATORY RECURSIVE DELEGATION CONTRACT and SPECIAL CAMPAIGN RULE unchanged. Assign nonoverlapping paths, independently validate worker test artifacts, and retain operator checkpoint evidence. Do not recursively create low-value duplicates to satisfy a count.
