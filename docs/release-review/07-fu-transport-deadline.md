# DG07 follow-up: adversarial transport deadlines

- Parent: `DIALECTIC-GRID-07-FOLLOWUP-STREAM-BUDGET-20261120-45981D`
- Dispatched OCP: `DIALECTIC-GRID-07-FU-TIMEOUT-TRANSPORT-20261120-B-20261120-4462FB`
- Review baseline: `25b4265de3afcd0847f22a4fe389b73e6662857a`
- Comparison: `agent/dg-040-web-analysis` at `7f07e440acdb1cd5dc9b975ec1f69b23424e27e5`
- Scope: host-only, fake fetch, no actual endpoints or implementation modifications.
- Decision: **FAIL for hard deadline**, **PASS for cooperative abort and comparison branch fallback**.

## Exact reproduction

Probe file: `docs/release-review/07-fu-transport-deadline.probe.mjs`. Bounded external watchdog: 85 ms per scenario; provider configured with `timeoutMs:20`. Assertion exit status is zero on both revisions.

From isolated worktree `/home/user/.ws-bridge/worktrees/dialectic-grid-dg07-timeout-transport`:

```sh
node docs/release-review/07-fu-transport-deadline.probe.mjs /home/user/.ws-bridge/worktrees/dialectic-grid-dg07-timeout-transport
node docs/release-review/07-fu-transport-deadline.probe.mjs /home/user/.ws-bridge/worktrees/dialectic-grid-web-analysis
```

Observed (20ms abort / 85ms external watchdog; `pending` means no settlement by watchdog, NOT a timeout rejection):

| Fake transport | Baseline 25b4265 | 7f07e44 | Abort delivered? | Provider timer cleared? |
|---|---|---|---|---|
| `fetch` never resolves | pending | pending | yes, once | no |
| 200 `text()` never resolves | rejects immediately (baseline calls missing `json()`) | pending | branch yes | branch no |
| 503 `text()` never resolves | pending | pending | yes, once | no |
| `fetch` rejects AbortError on abort | rejects `AI endpoint timed out` | local fallback resolved | yes, once | yes |
| 200 `text()` rejects AbortError on abort | rejects missing `json()` | local fallback resolved | branch yes | yes |
| fast 200 `text()` valid JSON | rejects missing `json()` | remote `hybrid-api` resolved | no | yes |

The baseline's happy-path JSON-only `response.json()` API explains the deliberate incompatibility of text-only mocks; it is **not** evidence of a baseline success-path defect. The baseline's `analyzeGrid` propagates provider rejection; branch 7f07e44 sanitizes remote errors and preserves the local report.

The comparison branch's fallback error is `Remote analysis unavailable; local results preserved (invalid response or connection failure).`; it does not leak error-body contents. A hung transport does not enter the fallback path at all.

## Code evidence

- Baseline `web/analysis.mjs:595-633`: timeout callback calls `controller.abort()` only; transport awaited at :602, error-body `response.text()` at :622, JSON at :627; `finally` clears timer only after settlement.
- Baseline `web/analysis.mjs:522`: direct `await provider.analyze`, without local fallback catch.
- Branch `web/analysis.mjs:605-649`: same abort-only deadline; `fetchImpl` awaited :612, HTTP error-body `response.text()` awaited :632, success-body `response.text()` awaited :639, `finally` clears at :647.
- Branch `tests/web_analysis_release.mjs:43-70`: malformed/oversized responses and immediate 503 are exercised but not never-settling promises, explaining uncovered liveness gap.

## Smallest correction recommendation (not implemented)

Enforce a real elapsed deadline around **the entire transport exchange**, not merely a signal: create one deadline promise that rejects with a stable timeout error after `timeoutMs`, `Promise.race` it against the fetch + all body reads + parsing, abort underlying transport when the deadline fires, and clear the timer in the outer finally. Reject/suppress late transport outcomes and ensure no unhandled rejections. Prefer bounded streaming body consumption in a separate wire-byte fix. If `AbortController` is absent, the elapsed deadline still needs to work. Ensure the caller sanitizes and locally falls back on the deadline error.

Note: races alone cannot cancel noncooperative transports or guarantee resource reclamation; they do guarantee caller settlement. Separate tests should prove that late remote success after deadline is ignored.

## Existing overlap and three narrower follow-ups

The catalog already contains `DG07-WIRE-ABORT-20261120-C` (reader cancellation and chunk boundaries) and `DG07-WIRE-HTTP-ERROR-20261120-A` (unbounded error-body buffering); they overlap the transport *path* but not the proposed deadline lifecycle and UI fallback tests. Avoid redispatching their work.

Three complete child prompt files are staged on this review branch:

1. `prompts/20261120-dg07-timer-lifecycle.md`: late settlement and timer cleanup; child identity `DG07-DEADLINE-TIMER-LIFECYCLE-20261120-A`.
2. `prompts/20261120-dg07-fallback-nonsettle.md`: application fallback liveness; child identity `DG07-DEADLINE-FALLBACK-20261120-B`.
3. `prompts/20261120-dg07-abort-unavailable.md`: missing AbortController and parameter boundaries; child identity `DG07-DEADLINE-NO-ABORT-20261120-C`.

**Operator blocker at 2026-11-20 13:57 UTC**: `chatgpt-ops status` returned `admission.allowed:false`, `concurrent_window_cap:0`, `worker_round_cap:0`, reason `resource health policy blocks admission`; host memory 90.19%, configured ceiling 88%. To avoid unsafe browser growth under load, no three new sends were initiated. Prompt files remain runnable when the operator has capacity. Native `run` may bypass soft policy, but no bypass was attempted.

## Limits

- Tests use injected fake promises and synthetic AbortSignals, not real browser network cancellation.
- External watchdog is deliberately independent; it observes pending state without making the provider settle.
- No real endpoints, live providers, CI, or source edits.
