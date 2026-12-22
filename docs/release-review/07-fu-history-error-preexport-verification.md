# DG07 error arbitration: pre-export verification

- OCP: `DIALECTIC-GRID-DG07-ERROR-ARBITRATION-VERIFY-PREEXPORT-20261121-20261121-4BB2C1`
- Parent: `DIALECTIC-GRID-DG07-HISTORY-STALE-SINK-ERROR-ARBITRATION-202611-20261121-E5ACBE`
- Baseline: `25b4265de3afcd0847f22a4fe389b73e6662857a`
- Candidate: `7f07e440acdb1cd5dc9b975ec1f69b23424e27e5`
- Scope: host-only, no browser/network/GPU/npm; implementation untouched.
- Isolated checkout: `/home/user/.ws-bridge/worktrees/dg07-preexport-4bb2c1`

## Verdict

**Reproduced in both revisions.** A successful analysis stores its report, a second rejected analysis emits an error status without invalidating the retained report, both export controls remain enabled, and exporting then replaces the failure status with a success message. Both local-success/hybrid-failure and hybrid-success/local-failure directions were observed at both revisions (four deferred-promise cases).

## Observed evidence

The executable adjacent harness `07-fu-history-error-preexport-verification.evidence.mjs` extracts the **actual** `runAnalysis`, `exportAnalysisJson`, and `exportAnalysisMarkdown` function bodies using `git show REV:web/app.mjs`. It evaluates the exact two export-control disabled assignments from `renderAnalysis`. Its controlled DOM is a minimal stand-in, not a browser DOM. Success reports come from real `analyzeGrid`; conversion uses real `analysisReportToJson` and `analysisReportToMarkdown`, not stub serializers. The second promise is deferred and rejected deterministically; identity of the preexisting report and exact export bytes are asserted.

| Revision | First success / second rejection | Error status after second run | Enabled JSON/MD | JSON SHA256 | Markdown SHA256 |
|---|---|---|---|---|---|
| both | local / hybrid | `Analysis failed: forced hybrid analysis error` | yes / yes | `21285bbddaf1779fbd8781ef128c7d835ed3ed49141b4867046d17f98646cb02` | `6d49cbbd4843a77ccf9b59148c9622c6d256369796d8ec180e441f402baad9f7` |
| both | hybrid / local | `Analysis failed: forced local analysis error` | yes / yes | `b5a6ffeafbea81360a0259f39fa986ffb9758783d6de0e000080e79875d48229` | `013064cffb6c01bd611ae1fc71e2055e19b57aaad6f10904a05bfb27d1e361da` |

- Before second run: first report mode is respectively `local` or `hybrid-api`; both controls enabled; prior success status is `good`.
- During second pending run: run button disabled; the export controls remain enabled.
- After rejection: failure status `error`; run button re-enabled; old report identity retained; export controls remain enabled.
- After JSON and Markdown exports: final status `good`, `Readable argument-analysis report exported.`, masking the immediately preceding analysis failure.
- JSON/MD size: local 5417/2340 bytes; hybrid 5613/2406 bytes.
- Exact extracted run/export function source SHA256 (both revisions): `59d7633fa0ab2b7c227bcc6d03062388caee579e5a32fd3a9799664f3503b97c`.
- All four assertions pass via `node docs/release-review/07-fu-history-error-preexport-verification.evidence.mjs` using Node v26.13.1.

## Source attribution

- `web/app.mjs:20`: `analysisReport` initialized to null.
- `web/app.mjs:359-364`: `renderAnalysis` sets export disabled flags from `!analysisReport` only.
- `web/app.mjs:433-436`: invalidation clears report and renders controls, but is not called by the error catch.
- `web/app.mjs:439-455`: the successful `await` assignment populates `analysisReport`; the catch only sets error status; finally restores run button.
- `web/app.mjs:459-468`: exports check report presence, invoke real serializers, then overwrite status with a success message.
- `web/analysis.mjs:477-524`: authentic local/hybrid report assembly and provider supplement.
- `web/analysis.mjs:643-650`: real schema-guarded JSON and Markdown converters.
- `web/index.html:177-178`: both exports initially disabled in static markup.

## Inferred, not directly observed

- Any browser-specific focus/paint or real download behavior; `download` was a capturing stand-in, while content conversion was real.
- Product decision on whether exports of a retained older result ought to remain enabled. The present behavior may be intentional retention; the issue is missing provenance/status arbitration.
- A status message after a real download API failure (outside this test scope).

## Remaining integration checks

1. Preserve the error prominently when exporting an explicitly retained earlier report; define a UX/product policy for stale sink versus current-run failure (no implementation authorized here).
2. Independently verify mixed JSON/Markdown export ordering and timestamps without status suppression.
3. Verify pending-run export behavior and clicks before the deferred failure, with independent byte identity checks.

No implementation source, main checkout, browser, network, or hardware was modified.

## Native operator follow-up receipts

Three distinct narrowly scoped OCP prompts were delivered via one native `chatgpt-ops run` invocation (exit 0), each with a separate adjacent retained prompt file:

| Receipt | Task | Scope |
|---|---|---|
| `55405` running | `DG07-PREEXPORT-FU-STATUS-PRECEDENCE-4BB2C1-B` | Error/export status order |
| `bb231` running | `DG07-PREEXPORT-FU-PENDING-EXPORT-4BB2C1-C` | Export during pending second run |
| `edfc7` running | `DG07-PREEXPORT-FU-SERIALIZER-PROVENANCE-4BB2C1-D` | Serializer and report provenance |

Receipt means dispatch, **not** completed review; inspect their checkpoints and actual evidence before integration.
