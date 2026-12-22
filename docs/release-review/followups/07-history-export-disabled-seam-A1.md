# DG07-HISTORY-EXPORT-PENDING-DISABLED-SEAM-20261121-A1

- OCP: `DIALECTIC-GRID-07-FU-HISTORY-EXPORT-INTERLEAVE-FOLLOWUP-PENDING-20261121-6CD252`
- Parent: `DIALECTIC-GRID-DG07-HISTORY-STALE-SINK-EXPORT-INTERLEAVE-202611-20261121-432558`
- Source baseline: `25b4265de3afcd0847f22a4fe389b73e6662857a`
- Candidate: `7f07e440acdb1cd5dc9b975ec1f69b23424e27e5`
- SHA256 of `web/app.mjs` at *both* commits: `f6589b733e18a1b4907f09e442f03dbff37cafd0f708af7cead8ccb536995dc4`
- Ownership: this report and adjacent isolated evidence only. Original app and implementation files untouched.

## Findings: observed via extracted original functions

1. `renderAnalysis()` computes both export button `.disabled` properties as `!analysisReport` (source around lines 359–364). There is no `pending` test.
2. `runAnalysis()` disables **only** the Run button before awaiting `analyzeGrid(...)`; it neither clears the prior sink nor calls `renderAnalysis()` at start (lines 439–457).
3. Both export handlers start `if (!analysisReport) return`; they neither inspect `.disabled` nor test run epoch, workspace revision, or pending promises (lines 459–470).
4. With no report initially, both exports stay disabled and direct calls do nothing. With an existing report, both stay enabled while the next analysis awaits and direct invocation exports the earlier report.
5. In a two-run overlap, whichever resolution **finishes last** assigns `analysisReport`, even if it belongs to the earlier invocation. The first completion also reenables Run while another promise remains pending.
6. On rejection the previous sink survives and remains exportable; status shows error. Explicit invalidation clears the sink and disables both buttons, but a pending successful promise can repopulate it later.
7. Setting the DOM `.disabled = true` manually does **not** stop direct handler invocation while a sink exists. Inferred browser/UI distinction: disabled native buttons do not provide ordinary user click activation, whereas source-level function invocation bypasses that affordance. No browser or accessibility tree was exercised here.

The above is the shared `web/app.mjs` behavior for both source SHAs. It does not establish any independent change in other candidate implementation files.

## Deterministic test evidence

Command: `node docs/release-review/followups/07-history-export-disabled-seam-A1.test.mjs`.

Result: **11/11 PASS** on Node.js v26.13.1; no browser, network, GPU, npm, or device used.

| Case | Sink / timing | Observed result |
|---|---|---|
| 01 | None, idle | Both buttons disabled |
| 02 | None, direct handlers | Zero downloads |
| 03 | Existing old report | Enabled; JSON and Markdown export old |
| 04 | None; first run pending | Disabled; direct handlers no-op |
| 05 | Old report; new run pending | Enabled; direct handlers export old |
| 06 | First run resolves | Enabled; exports new |
| 07 | Newer run resolves first, older later | Old result overwrites new |
| 08 | Older run resolves first, newer later | New final result; Run prematurely enabled |
| 09 | Failed run with old sink | Old remains exportable |
| 10 | Invalidate during pending run | Disabled and no export until eventual resolution |
| 11 | Manually disable both buttons with sink present | Direct handlers still yield two downloads |

Evidence is source-extracted `renderAnalysis`, `runAnalysis`, `exportAnalysisJson`, `exportAnalysisMarkdown`, executed in a Node VM with controlled deferred promises. Mocked report conversion and download capture mean the tests establish **which sink is selected and handler eligibility**, not fidelity of JSON/Markdown conversion or browser download lifecycle. Both versions of app code have identical SHA256. No real DOM click/a11y interaction was tested.

## Assessment

The button's disabled property is an **availability hint reflecting report existence**, not an in-flight guard, freshness guarantee, or handler authorization. The only handler guard is sink non-nullness. This permits export of a pre-existing analysis during a pending replacement and stale out-of-order results after overlapping invocations. Whether that is desirable is product policy; a fix would need an explicit contract on retain-vs-clear, report revision identity, and concurrent-run arbitration.

## Verification boundaries and follow-ups

Three narrowly owned independent checks are proposed/operated through canonical ChatGPT ABC: (1) native keyboard/disabled activation semantics, (2) export conversion timing & exceptions, and (3) pending-race success/failure arbitration. Each must preserve source immutability and provide independent source hashes and deterministic host-only evidence. Their receipts are **not** assumed complete merely by dispatch.

### Canonical dispatch attempt outcome

Three distinct `chatgpt-ops run ... --project dialectic-grid --priority 80` calls were actually made, each with the complete inherited recursive contract:

| Owned prompt file suffix | Native OCP task suffix | Observed dispatch outcome |
|---|---|---|
| `dom-event-disabled-6cd252.prompt.md` | `055576` | Exit 1: ChatGPT readiness timed out (navigation loaded, composer not interactive) |
| `snapshot-conversion-6cd252.prompt.md` | `5AD3F1` | Exit 1: no free tab slot; finished tabs occupy slots |
| `pending-invalidate-6cd252.prompt.md` | `9775B6` | Exit 1: no free tab slot; finished tabs occupy slots |

**Fail-closed:** no browser cleanup, retries, second transport, or replacement tasks. All three fully executable prompt files are preserved adjacent to this report for operator-managed capacity recovery. These are actual attempted operator admissions, **not** successful dispatch/delivery and not child completion.
