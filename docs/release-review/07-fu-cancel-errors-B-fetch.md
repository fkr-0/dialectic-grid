# DG07 fetchImpl abort, late rejection and diagnostic getter oracle

- OCP: `DIALECTIC-GRID-07-FU-CANCEL-ERRORS-B-FETCH-20261121-B5C647`
- Unique identity: `DG07-CANCEL-ERRORS-B-FETCH-20261121`
- Parent: `DIALECTIC-GRID-DG07-CANCEL-LIFECYCLE-FU-B-CANCEL-ERRORS-20261121-A99F95`
- Pinned HEAD: `25b4265de3afcd0847f22a4fe389b73e6662857a`
- Scope: host-only fixtures; no live provider, shared-source or hardware mutations.

## Verified production distinction

The existing `createOpenAICompatibleProvider` starts a timer which calls `controller.abort()` but awaits `fetchImpl`, `response.text()` and `response.json()` without racing their completion against abort. An abort-insensitive `fetchImpl` or HTTP error body therefore leaves `analyze()` pending after the timer fired. A late fetch rejection named `AbortError` is converted into `AI endpoint timed out` **only after** the late rejection; a late HTTP 418 status can instead yield `HTTP 418: late body` despite the expired timer. An HTTP 503 `text` getter throw is caught and yields `HTTP 503` without needing a timeout.

The independent *candidate* harness races fetch and body reads against an abort rejection, removes its listener in `finally`, and clears its timer after settlement. It verifies that later fetch/body rejection is observed, not unhandled; a timeout wins the race, while a getter failure that happens first preserves HTTP status. It does **not** demonstrate transport cancellation, native network teardown, or physical stream/reader cleanup. The candidate is not installed in `web/analysis.mjs`.

## Transcript

`node --test docs/release-review/07-fu-cancel-errors-B-fetch.test.mjs`

- 12 tests, 12 passed, 0 failed; approximately 982 ms.
- Five pinned-provider cases: fetch hang, late AbortError, late HTTP status, error-body text getter throw, body text hang.
- Seven child-process candidate cases: fetch hang, late rejection, late status, text getter throw, text hang, text late rejection and JSON hang.
- Candidate records: listener adds/removes 1/1, timer clears 1, unhandled rejections 0 throughout. Timeout cases abort exactly once; getter error settles before timeout. Candidate records elapsed 16–23 ms (includes a 15 ms late-rejection observation window).
- Each child has a 1200 ms independent kill watchdog; no stderr warning occurred.

Initial test run had one oracle expectation error: synchronous `text` getter failure settled before the five-millisecond timeout, so the signal was correctly *not* aborted. The assertion was fixed; the rerun passed 12/12.

## Further investigation

Three distinct follow-up prompt files under `docs/release-review/prompts/` cover hostile thenables/accessors, synchronous abort setup gaps, and timer/late-completion edge cases. Dispatch and completion receipts are separate from these test results.

## Canonical operator dispatch receipt (2026-11-21)

`chatgpt-ops run docs/release-review/prompts/07-fu-cancel-errors-B-fetch-{thenable,abort-gap,timer}-20261121.md --project dialectic-grid --priority 75` was executed with three explicit file paths; exit code 0, all three reported `sent` and `running`:

| Follow-up | OCP short ref | Reported state |
|---|---|---|
| `DG07-CANCEL-FETCH-THENABLE-20261121-A` | `d5945` | running |
| `DG07-CANCEL-FETCH-ABORT-GAP-20261121-B` | `b94d2` | running |
| `DG07-CANCEL-FETCH-TIMER-20261121-C` | `2f512` | running |

These are delivery receipts, not validated child results; collect each final checkpoint and review its test artifacts before changing production code.
