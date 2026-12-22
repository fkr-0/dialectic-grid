# DG07 multipart refusal/tool/image qualification

- OCP: `DIALECTIC-GRID-07-FU-REFUSAL-PARTS-20261120-843AA6`
- Parent: `DIALECTIC-GRID-DG07-FU-MULTIPART-DISCRIMINATORS-20261120-20261120-396034`
- Baseline: `25b4265de3afcd0847f22a4fe389b73e6662857a`
- Candidate: `7f07e44`
- Scope: isolated detached worktree; original commits remain read-only; no endpoint calls, deployment, CI, or source edits.

## Verdict

**FALSIFIED: candidate still accepts remote JSON mixed with refusal, tool call, image, or unknown content parts.** The accepted remote summary (`REMOTE_ACCEPTED`) silently masks those discriminators. No regression relative to baseline: both accept the same ten unsafe mixed cases. Candidate improves refusal-only handling by returning local fallback rather than throwing.

At candidate `web/analysis.mjs:574-580`, `extractAssistantContent` accepts any string content or concatenates only `item.text` from all content parts, dropping every non-text part without checking `item.type`, `message.refusal`, `message.tool_calls`, `choice.finish_reason`, or role. `parseJsonObject` at 583-588 parses the concatenated JSON; candidate `analyzeGrid` at 523-535 then accepts sanitized result. Baseline extraction at 559-565 behaves identically and baseline `analyzeGrid` at 521-524 lets refusal-only errors propagate.

## Fake-fetch matrix

Each fixture is one `ok:true` fake response, one request, valid six-field analysis JSON where indicated. The test validates local grid preservation and emits observed acceptance; *green test status means classification recorded, NOT security acceptance*.

| Case | Baseline 25b4265 | Candidate 7f07e44 | Expected security disposition |
|---|---|---|---|
| Plain text-only JSON part | accepted | accepted | accept |
| Refusal part then JSON text | **accepted** | **accepted** | reject |
| JSON text then refusal part | **accepted** | **accepted** | reject |
| `message.refusal` plus JSON string | **accepted** | **accepted** | reject |
| `message.tool_calls` plus JSON string | **accepted** | **accepted** | reject |
| `finish_reason:tool_calls` plus JSON | **accepted** | **accepted** | reject |
| Image part then JSON text | **accepted** | **accepted** | reject |
| JSON text then image part | **accepted** | **accepted** | reject |
| Tool part, refusal part, JSON | **accepted** | **accepted** | reject |
| JSON, tool part, refusal part | **accepted** | **accepted** | reject |
| Unknown audio part plus JSON | **accepted** | **accepted** | reject |
| Refusal only (no JSON) | throws | local fallback | reject |

The local `cells` and `grid.title` were preserved in all reported candidate cases. But `engine.mode=hybrid-api`, `semanticProvider.summary=REMOTE_ACCEPTED` and no `providerError` in each mixed case. This is semantically inconsistent: local preservation alone does not prove refusal-safe presentation.

## UI/report propagation

Candidate `web/app.mjs:416-425` displays `semanticProvider.summary` whenever present, and `web/analysis.mjs:715-720` renders it in exported Markdown. `analysisReportToJson` serializes the same report. Thus accepted mixed remote summary reaches report and UI; observed fake-fetch report object, static projection path (not browser E2E). `web/app.mjs:435` resets report before a fresh analysis action, limiting stale retention along that action, but deeper UI races require separate qualification.

## Exact local commands and results

```sh
git diff 25b4265 7f07e44 -- web/analysis.mjs
DG_ANALYSIS_REF=25b4265 node --test docs/release-review/evidence/07-fu-refusal-fake-fetch.test.mjs
# 12 tests, 12 pass, 0 fail (baseline refusal-only throws, explicitly captured)
DG_ANALYSIS_REF=7f07e44 node --test docs/release-review/evidence/07-fu-refusal-fake-fetch.test.mjs
# 12 tests, 12 pass, 0 fail (candidate refusal-only local fallback)
node --test tests/web_core.mjs tests/web_analysis_release.mjs
# 24 tests, 24 pass, 0 fail (baseline worktree: release test absent from baseline)
```

Evidence: [07-fu-refusal-fake-fetch.test.mjs](evidence/07-fu-refusal-fake-fetch.test.mjs); deterministic fake fetch; never contacts model.invalid.

## Remediation acceptance criteria

1. Reject the *entire* remote candidate before extraction if message refusal, tool call flags, non-assistant role or non-successful finish reason appear; define explicit null/absent finish-reason contract.
2. Typed multipart extraction should accept only approved text parts with string `text`, not erase unsupported/unknown parts. Reject refusal/image/tool/audio even if valid JSON text is also present.
3. Ensure refusal/error yields `semanticProvider=null`, `engine.mode=local`, sanitized provider error, stable local cells, and no remote summary in UI/Markdown/JSON.
4. Regression tests must assert secure rejection (not merely output recording) across all permutations.

## Follow-up dispatch, capacity and overlap

At 2026-11-20 17:45Z, `chatgpt-ops status` reported `operator.admission.allowed=false`, `resource health policy blocks admission`: host memory 81.85% against 66% ceiling, 23 running tasks and 693 queued. Did **not** force actual ABC dispatch or grow fleet. Three distinct executable follow-up prompts preserved under `evidence/`:

- `dg07-refusal-envelope-20261120-a.md` — envelope flags, roles, finish reasons.
- `dg07-multipart-part-types-20261120-b.md` — part-type discriminators/ordering.
- `dg07-refusal-ui-projection-20261120-c.md` — UI/report masking and races.

All three include the mandated recursive contract unchanged. These are **prepared, not dispatched**; run canonical `chatgpt-ops run <file> --project dialectic-grid --priority 80` only when admission is healthy, after checking duplication. Existing sibling DG07 multipart, stream budget, transport, error/UI lanes may overlap; scope each to the named discriminator and artifact. No source edits recommended from this lane.
