# DG07 export C3 — provider rejection after successful analysis

- OCP: `DIALECTIC-GRID-DG07-EXPORT-STATE-C3-PROVIDER-REJECT-20261121-C1AAD9`
- Unique lane: `DG07-EXPORT-STATE-C3-PROVIDER-REJECT-20261121-A`
- Baseline: `25b4265de3afcd0847f22a4fe389b73e6662857a`
- Candidate: `7f07e440acdb1cd5dc9b975ec1f69b23424e27e5`
- Node host-only harness: `tests/07-export-c3-provider-reject.mjs`
- Invocation: `node tests/07-export-c3-provider-reject.mjs`
- Outcome: **8/8 PASS** (four cases at each pinned revision).
- Scope: no browser, npm, device, network, GPU, source edits, deployment, push, CI or cleanup.

## Evidence

The test executes the exact extracted `invalidateAnalysis`, `runAnalysis`, and `saveCell` function bodies from each revision's `web/app.mjs` under a deterministic VM with stubbed workspace, status and DOM. It does not claim to execute a full browser DOM integration.

| Case | Baseline | Candidate | Verifiable assertion |
| --- | --- | --- | --- |
| Previous successful report, new provider request pending then rejected | PASS | PASS | prior report and enabled export controls retained; error status; analysis button restored |
| Previous successful report, pending new request, changed save then rejection | PASS | PASS | revision increments, report invalidates, exports disabled; late rejection does not restore report |
| Disabled button restoration | PASS | PASS | analysis button disabled while pending, enabled in `finally` after failure |
| Status precedence | PASS | PASS | changed-save success status is later replaced by `Analysis failed: late rejection` |

## Exact source control-flow

- `web/app.mjs:34-38`: `status` replaces the single status text and kind.
- `web/app.mjs:360-367`: export buttons reflect `analysisReport`, not whether a provider is pending.
- `web/app.mjs:434-437`: `invalidateAnalysis` clears report and re-renders.
- `web/app.mjs:439-456`: `runAnalysis` disables button, assigns report only after fulfilled `await`, catches rejection and restores button in `finally`.
- `web/app.mjs:628-655`: a changed cell save invalidates report and awaits persistence status.
- `web/analysis.mjs:477-523`: `analyzeGrid` awaits provider and only assigns sanitized semantic results on fulfillment.
- `web/core.mjs:220-233`: successful changed edit increments revision.

These source locations are identical for relevant `app.mjs` portions on the baseline and candidate; candidate changes `web/analysis.mjs` provider handling, not the `app.mjs` status arbitration.

The exact `web/app.mjs` blob SHA-256 is `f6589b733e18a1b4907f09e442f03dbff37cafd0f708af7cead8ccb536995dc4` on **both** pinned revisions.

## Interpretation and qualification

A pending request does **not** immediately clear an earlier successful report. Once the provider rejects, the earlier report remains exportable unless a changed save invalidated it in the meantime. This behavior is consistent between pinned revisions, but a user could export an earlier revision while a new analysis is pending; such an export needs separately explicit product policy.

After a changed save, the previous report is invalidated and remains so on late provider rejection. The final status, however, reports the rejected analysis rather than the newer successful save. This is an observable precedence issue, not a failure of the save or its provenance.

A rejected provider does not erase a successful previous analysis. The test deliberately does not assert that the provider's rejection preserves a *new* local report: `analyzeGrid` rejects before a new report is published, and the older report remains.

## Follow-up boundaries

Follow-ups should independently examine (1) provider reject after unchanged save, (2) repeated concurrent analyses and out-of-order failures, and (3) report exports during a pending request with a changed grid/revision. These are separate seams from the four owned C3 assertions. Do not duplicate the parent's larger export-state ownership.

## Reproducibility

`node tests/07-export-c3-provider-reject.mjs` prints eight case records, all `PASS`; zero exit status. The test uses `git show` to extract each pinned version and never mutates either source revision.

## Mandatory follow-up dispatch (fail-closed)

Three distinct prompt files were authored and submitted together using canonical `chatgpt-ops run ... --project dialectic-grid --priority 80`. The operator admitted identities but **none was delivered**, because ABC refused unsafe window mutation:

- `DIALECTIC-GRID-20261121-DG07-C3-REJECT-UNCHANGED-SAVE-C1AAD9-20261121-129A9C`: fleet `chatgpt/1` required one removal; zero proven recyclable targets.
- `DIALECTIC-GRID-20261121-DG07-C3-REJECT-OVERLAP-C1AAD9-20261121-9C1A48`: fleet `chatgpt/0` required one removal; zero proven recyclable targets.
- `DIALECTIC-GRID-20261121-DG07-C3-PENDING-EXPORT-REVISION-C1AAD9-20261121-05698E`: same `chatgpt/0` refusal.

Do not retry blindly; resume only after operator-proven safe capacity. The three executable prompt files remain in `prompts/20261121-dg07-c3-*.md`; their distinct scopes are unchanged-save precedence, overlapping request race, and pending export/revision identity. No direct browser manipulation or cleanup was attempted.
