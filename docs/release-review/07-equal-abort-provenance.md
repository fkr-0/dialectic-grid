# DG07 equal AbortError provenance — independent verification

- Parent OCP task: `DIALECTIC-GRID-ABORT-PROVENANCE-20261120-312731`
- Catalog prompt: `dialectic-grid-abort-provenance-20261120-312731`
- Dispatch attempt: `9e1282d4cdff4f148dcc845c52abf0b1`
- Repository: `dialectic-grid`
- Baseline: `25b4265de3afcd0847f22a4fe389b73e6662857a`
- Candidate: `7f07e440acdb1cd5dc9b975ec1f69b23424e27e5`
- Runtime: Node `v26.13.1`
- Worktree: `/home/user/.ws-bridge/worktrees/dialectic-grid-f52b1028` (candidate); baseline comparator: `/home/user/.ws-bridge/worktrees/dialectic-grid-d36ae29f`
- Scope: host-only injected transport tests; production source read-only and unchanged.

## Result

**Abort provenance is not preserved at either fetch or body consumption.** An injected transport-origin AbortError with the deadline timer still pending is treated identically to an AbortError caused by the actual AbortController deadline.

The test uses `signal.aborted` as an independent provenance oracle:
- transport-origin failures: `signal.aborted === false`
- deadline-triggered failures: `signal.aborted === true`

| Stage / source | Baseline observed | Candidate observed | Signal at rejection |
|---|---|---|---|
| `fetchImpl` throws transport AbortError | `Error: AI endpoint timed out` | `Error: AI endpoint timed out` | false |
| Fetch promise rejected by deadline abort | `Error: AI endpoint timed out` | `Error: AI endpoint timed out` | true |
| `response.json()` / `response.text()` throws transport AbortError | `Error: AI endpoint timed out` | `Error: AI endpoint timed out` | false |
| Body consumer rejected after deadline abort | `Error: AI endpoint timed out` | `Error: AI endpoint timed out` | true |

Exact direct provider error tuple for all eight baseline/candidate phase tests:

```js
{ name: "Error", message: "AI endpoint timed out", code: null }
```

The fetch/body-stage transport-origin AbortErrors are therefore false timeout labels. The real timer-triggered errors are correctly assigned the timeout message at the provider wrapper level, but the wrapper erases their origin in exactly the same way.

## Candidate integration seam

Candidate `web/analysis.mjs:607-608` starts a timer that calls `controller.abort()`, but does not record that the deadline actually fired. Candidate `web/analysis.mjs:643-645` catches every error whose name is `AbortError` and converts it into a plain `Error("AI endpoint timed out")`. This conflates transport cancellation with local deadline cancellation and destroys the identifying name.

Candidate `web/analysis.mjs:525-534` then maps only errors still named `AbortError` to the report label `timeout`. An externally supplied provider AbortError without any timer is thus falsely labelled timeout. Conversely, the candidate's own provider wrapper has already converted a real timer AbortError to ordinary `Error`, so `analyzeGrid()` reports `invalid response or connection failure` even when `signal.aborted === true`.

An integration test exercised both routes. Four provider failures (fetch transport, fetch deadline, `response.text()` transport, `response.text()` deadline) all produced:

```text
Remote analysis unavailable; local results preserved (invalid response or connection failure).
```

A direct external provider throwing AbortError with no timer produced:

```text
Remote analysis unavailable; local results preserved (timeout).
```

In all failed-provider integration cases the candidate preserved `semanticProvider === null` and `engine.mode === "local"`; the local analysis remains intact. The bug is the reported cause, not local-result retention.

## Baseline/candidate source anchors

- Baseline `web/analysis.mjs:596-598`: timer creation/abort.
- Baseline `web/analysis.mjs:629-632`: every AbortError rewritten as plain timeout Error.
- Candidate `web/analysis.mjs:607-608`: timer creation/abort; no explicit deadline provenance bit.
- Candidate `web/analysis.mjs:638-645`: candidate consumes `response.text()` (json fallback remains) and rewrites every AbortError as plain timeout Error.
- Candidate `web/analysis.mjs:525-534`: report-level type-name classification; it mistakes arbitrary AbortError for timeout and misses wrapped deadline failures.

The requested parent document `docs/release-review/07-timeout-equal-order.md` was not present in this candidate worktree. The related `docs/release-review/07-web-analysis.md` was inspected; it already lists timeout-vs-connection distinction as a follow-up gap.

## Reproduction

Test artifact: `tests/07-equal-abort-provenance.mjs`

Command:

```sh
DG_BASELINE_ANALYSIS=/home/user/.ws-bridge/worktrees/dialectic-grid-d36ae29f/web/analysis.mjs \
  node --test tests/07-equal-abort-provenance.mjs
```

Observed result:

```text
tests 11
pass 11
fail 0
exit 0
```

The test covers fetch/body failures at baseline and candidate, timer/no-timer signal state, direct-provider analyzeGrid classification, and the candidate provider-to-report integration seam. Candidate module SHA-256: `3a2ac5de0c09c6eff436cbce2c9cb14a33b636e84c15d2dc3fa3517054ec57e9`. Baseline module SHA-256: `9d6b96d5474416766125f3b5e5e25a5873a73a0c125e8086223b1c60afc5466c`. Test SHA-256: `a9dc796b4cb915ca474037462dcc3d68881a878e3934fed9e944bc69e37553db`.

## Smallest regression contract

The deadline callback must record provenance before aborting, e.g. a per-request boolean `deadlineExpired` set only inside the timeout callback. When fetch or body consumption rejects:
1. classify as timeout only when this request's own deadline callback has fired;
2. emit a distinct typed/sentinel timeout error (for example `name === "TimeoutError"`) from the provider wrapper;
3. preserve transport-origin AbortError as cancellation/transport failure, not timeout;
4. make `analyzeGrid()` recognize only the typed timeout sentinel—not arbitrary `AbortError.name`—for its timeout label;
5. retain local analysis and the existing generic failure fallback for non-timeout provider errors.

Required regression pairs at both fetch and body stages: deadline false + AbortError must not label timeout; deadline true + AbortError must label timeout. Also retain controls for ordinary transport Error and direct custom provider rejection. No production changes were made in this task.

## Verification boundaries

- Host-only Node tests; no browser, external network, device or live endpoint.
- Only the candidate worktree's exclusive test and this report are authored. Baseline and original checkout remain unchanged.
- No commit, push, tag, CI or deployment performed.
- Three distinct follow-up prompts are prepared under `agent-prompts/dg07-equal-abort-followups-20261121/`. Their catalog/task/dispatch outcomes are recorded separately below after canonical operator admission.


## Canonical follow-up campaign — actual dispatch receipts

All three unique prompt files were published to catalog revision 6511+ and admitted as separate OCP tasks at priority 75. The dispatcher rendered the same complete recursive delegation contract and campaign rule in each prompt. Each exact `chatgpt-ops task dispatch` returned a successful receipt; all three were observed as `running` in the project OCP task listing (not merely drafted or queued).

| Ownership | Catalog prompt | OCP task | Dispatch attempt | State / ABC route |
|---|---|---|---|---|
| Fetch-stage transport vs deadline | `dialectic-grid-dg07-equal-abort-fetch-20261121-a` | `DG07-EQUAL-ABORT-FETCH-20261121-A` | `be117253df0d4a0c81fcbead44934d6a` | running; slot 3, route generation 166; target `92565902F4D2421E4B59EFE2CB3A4380` |
| Response-body transport vs deadline | `dialectic-grid-dg07-equal-abort-body-20261121-b` | `DG07-EQUAL-ABORT-BODY-20261121-B` | `240b9d09313b4ca3b271c72bc858ab22` | running; slot 3, route generation 167; target `95125126162D6316FD21C1E5F96D6EE2` |
| `analyzeGrid()` classification seam | `dialectic-grid-dg07-equal-abort-classifier-20261121-c` | `DG07-EQUAL-ABORT-CLASSIFIER-20261121-C` | `430b90f546714dcbad4bb66fb909071d` | running; slot 2, route generation 40; target `62C9F0E97B7A89AAD2ECA3F23E0CF44A` |

Prompt sources are preserved in:
- `agent-prompts/dg07-equal-abort-followups-20261121/01-fetch.md`
- `agent-prompts/dg07-equal-abort-followups-20261121/02-body.md`
- `agent-prompts/dg07-equal-abort-followups-20261121/03-classifier.md`

The operator's third attempt emitted a transient `no free live slot in fleet chatgpt` warning during natural semantic self-sync; the same canonical dispatch then completed with the slot-2 receipt above. No slot provisioning, browser operation, or forced capacity change was attempted. Child worker receipts are dispatch evidence only; their tests/reports remain uncollected and require integration review.
