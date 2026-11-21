# DG07 equal-tick microtask and cleanup stress

- OCP task: `DIALECTIC-GRID-MICROTASK-CLEANUP-20261120-6838C5`
- Parent: `DIALECTIC-GRID-07-TIMEOUT-EQUAL-ORDER-20261120-C0B555`
- Baseline: `25b4265de3afcd0847f22a4fe389b73e6662857a`
- Candidate: `7f07e440acdb1cd5dc9b975ec1f69b23424e27e5`
- Worktree: `/home/user/.ws-bridge/worktrees/dialectic-grid-61880c4d`
- Scope: host-only tests and review documentation. No production files changed.

## Result

**PASS.** The independent stress suite passes **8/8** tests. The complete web test suite passes **37/37**, exit 0. No live provider or network request was made. The test substitutes a 10 ms fake timer, while retaining the real JavaScript Promise, thenable, `queueMicrotask`, and `AbortController` semantics.

## Source and parent context

The provider timeout lifecycle is in `web/analysis.mjs`: default `timeoutMs = 30000` (candidate around line 595), a bounded input check (candidate line 600), `AbortController` creation (line 607), timer scheduling which aborts the signal (line 608), passing `signal` to the injected fetch implementation (around line 624), and timer cancellation in `finally` (line 647).

The baseline already had the AbortController/timer/finally mechanism (baseline lines approximately 585–633). This report therefore makes no claim that candidate 7f07e44 introduced the timeout. The candidate added a timeout-value range check and made adjacent response/error handling changes; the stress tests independently exercise the existing timeout/cleanup lifecycle.

The specifically requested `docs/release-review/07-timeout-equal-order.md` is **absent** at the pinned candidate. I used the available `docs/release-review/07-web-analysis.md` as context and did not synthesize the missing parent report.

## Deterministic scenarios

| Scenario | Controlled ordering | Observed behavior |
|---|---|---|
| Timer-first / queued transport microtask | Invoke the 10 ms timer callback synchronously before draining the queued transport microtask | Abort event rejects the transport promise; provider maps the AbortError to `AI endpoint timed out` |
| Already-fulfilled transport | Transport returns `Promise.resolve(response)`; timer callback fires before the awaiting continuation runs | Fulfilled promise remains fulfilled; later abort does not retroactively replace its result |
| queueMicrotask precedence | Queue a microtask which resolves the transport promise, then fires the timer in that same microtask | Promise settlement wins although the abort occurs before the consumer continuation |
| Synchronous thenable | Return an object with a synchronous `then`; fire timer before Promise assimilation's thenable job | Signal is already aborted when `then` runs; timer-first rejection wins |
| Nested Promise chain | Settle through nested `Promise.resolve().then(...)` jobs before firing timer | Transport-first result remains fulfilled |
| Non-abort rejection | Transport rejects without an abort | Provider `finally` removes the pending timer |
| Late rejection after timeout | Abort rejects the awaited transport; transport's separately queued late rejection occurs afterwards | No unhandled rejection observed by the Node process listener or test runner |
| Transport cleanup | Fake transport registers an abort listener and removes it on abort/normal disposal | Listener cleanup callback runs and provider timer handle is cleared |

The key precedence rule is settlement order, not the time at which the `await` continuation happens to execute. Once the awaited transport promise has been fulfilled, a later abort event does not change that settled promise. Conversely, if the timer aborts before transport settlement, the transport's AbortSignal-aware rejection determines the result. Promise/thenable assimilation runs through jobs, so the test cases deliberately distinguish synchronous invocation from the queued thenable job and from later nested microtasks.

## Cleanup interpretation and limits

- Provider-owned cleanup is timer cleanup in `finally`; the candidate provider does not itself install a JavaScript `abort` event listener on the signal. The signal listener in these tests is installed by the injected transport double to model a signal-aware transport, and that double explicitly removes its listener on abort or normal disposal. Do not interpret the test as proving internals of the browser's native fetch implementation.
- The late-rejection case verifies that the Promise returned by the injected transport remains observed by the provider's `await`; a later transport rejection does not escape as an unhandled rejection in this controlled scenario.
- The suite does not establish browser-engine timer accuracy, actual wall-clock scheduling under load, or native fetch implementation details. The 10 ms duration is a controlled delay value; the callback is manually advanced so no test depends on flaky wall-clock sleep.
- The public `analyzeGrid` catch path still uses a generic connection/invalid-response category for an ordinary timeout error (the provider normalizes AbortError to a plain Error with message `AI endpoint timed out`). That behavior is outside this test-only task and remains a possible separately scoped refinement; no raw exception body is surfaced by this suite.

## Verification

- `node --test tests/web_analysis_equal_microtask_cleanup.mjs` — **8 passed, 0 failed**, exit 0.
- `node --test tests/web_*.mjs` — **37 passed, 0 failed**, exit 0.
- `git diff --check` — exit 0.
- Candidate HEAD equals the pinned candidate; baseline and candidate full object IDs were verified with `git rev-parse`.
- The initial harness execution failed because its local report fixture omitted `totals` and `cells`, which the real provider prompt builder reads. The fixture was corrected; both final test commands above were run after correction.

## Delegation and dispatch status

Three distinct, narrow follow-up prompts are preserved for canonical operator dispatch:

1. `agent-prompts/timer-arbitration-20261121.md` — independent timer/transport arbitration.
2. `agent-prompts/thenable-microtask-20261121.md` — synchronous thenable and nested microtask edge cases.
3. `agent-prompts/abort-cleanup-20261121.md` — listener lifecycle, repeated calls, late settlement and rejection surveillance.

**Dispatch remains blocked, not silently claimed as complete.** The currently exposed authenticated projmgrauth tool set provides `ocp_prompt_catalog` as read/search/get and `ocp_task_create`, but does not expose the catalog prompt publish/create action or the `ocp_task_dispatch` action required by the canonical fleet conductor flow. The catalog search for `dialectic-grid-equal-microtask` returned no matching prompt. The fleet skill explicitly requires the dedicated OCP MCP actions for prompt publication and dispatch and prohibits using workspace shell commands for dispatch/status; therefore I did not attempt a CLI or browser workaround. The three prompt files are complete, uniquely identified, contain the recursive delegation and special campaign contracts, and are ready for the operator to publish and dispatch once those canonical actions are available.

No child completion or dispatch receipt is asserted. The follow-ups are intended as independent verifiers, and their artifacts must be inspected before any integration conclusion.

