# DG07 timeout precedence — independent verification

- OCP: DIALECTIC-GRID-07-ABORT-FU-TIMEOUT-PRECEDENCE-20261120-BF7440
- Parent: DIALECTIC-GRID-DG07-ABORT-FU-ERROR-PRIVACY-20261120-B-20261120-4F7173
- Baseline HEAD: 25b4265; candidate: 7f07e44 (7f07e440acdb1cd5dc9b975ec1f69b23424e27e5)
- Scope: isolated managed worktree; no source modifications, networking, browser or deployment.
- Prerequisite docs/release-review/07-abort-fu-error-privacy.md was absent from the source checkout; its assertions could not be independently cross-checked.
- Reproduce: node docs/release-review/07-abort-fu-timeout-precedence.test.mjs
- Observed: exit 0, 12/12 checks, Node v26.13.1. Equal-time scheduling explicitly executes transport settlement before deadline, not an assertion about real event-loop ordering.

## Evidence matrix

| Phase | HTTP 500 settles | Abort-aware | Ignores abort |
|---|---|---|---|
| fetch | deadline - 1 ms | HTTP 500 with body | HTTP 500 with body |
| fetch | deadline, transport first | HTTP 500 with body | HTTP 500 with body |
| fetch | deadline + 1 ms | AI endpoint timed out | HTTP 500 with body after deadline |
| response.text | deadline - 1 ms | HTTP 500 with body | HTTP 500 with body |
| response.text | deadline, body first | HTTP 500 with body | HTTP 500 with body |
| response.text | deadline + 1 ms | HTTP 500 with no detail | HTTP 500 with body after deadline |

Source evidence: web/analysis.mjs createOpenAICompatibleProvider sets a timer calling controller.abort(); it does not race a rejecting deadline promise against fetch/text operations. Non-OK response.text is enclosed in a catch that discards all text errors, including AbortError. The outer AbortError conversion therefore cannot observe that error.

## Promise.race implications and proposed precedence contract

Current code contains no Promise.race for timeout enforcement. Introducing one requires explicit loser handling:
1. Define monotonic deadline D at request entry; at t < D allow a settled HTTP result, and at t >= D report timeout. Explicitly choose timeout-first for equal timestamps, independent of callback enqueue order.
2. Maintain a dedicated deadline rejection with single settlement arbitration, separate from AbortController (which is only cancellation signalling). Apply the deadline across fetch, non-OK text, and success-body parsing, not only headers.
3. Attach rejection observers to all losing promises; a Promise.race attaches handlers to input promises, but it does NOT cancel underlying I/O or its memory retention. If a losing promise never settles, its pending continuation and captured objects can remain reachable; physically cancel streams where supported and cap body collection.
4. AbortError thrown during non-OK text due to deadline must not be swallowed as empty detail. Other body-read failures should be classified separately and must not leak private response body.
5. On deadline win, abort once, clear timer, detach resources where possible, avoid later response overwrite or unhandled rejection; test early/late/equal schedules with explicit microtask flushing.

## Gaps / falsification agenda

- Equal-deadline timer-first order not covered by this test (the harness deliberately chooses response-first).
- Native fetch stream abort behavior and rejections after consumer settlement not observed; injected mocks only.
- No heap/GC profiling of indefinitely pending losers; Promise.race retention is a semantic concern, not measured memory evidence.
- No review of unavailable parent privacy report.
- This is verification and a contract proposal, not a source fix or release approval.

## Next steps

- Independently test timer-first equal-deadline schedules and multiple microtask orderings.
- Verify stream reader cancellation, HTTP error body secrecy, and timeout propagation.
- Check late rejection / never-settling transport memory semantics; propose a minimal reference arbiter without editing production source.
