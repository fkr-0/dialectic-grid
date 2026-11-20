# DG07-FU-STREAM-SHAPES-20261120-C — Response envelope and fallback review

- Dispatched OCP: `DIALECTIC-GRID-07-FU-ENVELOPE-SHAPE-20261120-C-20261120-624BD7`
- Parent: `DIALECTIC-GRID-07-FOLLOWUP-STREAM-BUDGET-20261120-45981D`
- Host-only, fake fetch only; baseline `25b4265de3afcd0847f22a4fe389b73e6662857a`; review HEAD `7f07e440acdb1cd5dc9b975ec1f69b23424e27e5`.
- Isolated worktree: `/home/user/.ws-bridge/worktrees/dg07-fu-envelope-shapes-624bd7`, branch `agent/dg07-fu-envelope-shapes-624bd7`.
- No implementation modifications, provider calls, live endpoint traffic, CI, push or deployment.

## Observed fake-response matrix

| Fake response | Result | Evidence |
| --- | --- | --- |
| Broken outer JSON `{` | Local fallback; semanticProvider null; revision/cells remain | independent test 1, `analysis.mjs:641` |
| Array content parts with direct string `text` | Hybrid accepted | independent test 2, `analysis.mjs:574-580` |
| Content part with `text: {value: validJSON}` | Local fallback despite plausible nested content | independent tests 1-2, `analysis.mjs:578` |
| JSON-only fake response (without `text()`) | Hybrid accepted | independent test 3, `analysis.mjs:638-640` |
| JSON-only with 300k content | Local fallback, but JSON stringify occurs before length guard | independent test 3, `analysis.mjs:639` |
| HTTP 502 with 8 MiB fake error body | All 8 MiB read; no private body text leaked into report; local fallback | independent test 4, `analysis.mjs:629-636` |
| Valid JSON escaped lone high/low surrogate and supplementary Unicode | Hybrid accepted; raw JS lone surrogate retained; local cells unchanged | independent test 5, `analysis.mjs:583-588` |
| Invalid nested text and secret marker | Sanitized generic providerError, no marker in report | independent test 1, `analysis.mjs:525-535` |

The matrix is observational: all five independent Node tests pass because they assert actual behavior, including undesirable acceptance and unbounded-read characteristics. The existing release suite passes too.

## Findings and smallest corrective proposals

1. **HTTP non-2xx body read is unbounded** (medium): `response.text()` consumes the entire body before `excerpt(...,240)`. The success-path response has a 256 KiB character guard, but the error path does not. Limit consumption via a shared streaming reader with byte cap, or avoid reading the error body entirely (the latter is the smallest safe fix since `analyzeGrid` deliberately suppresses provider details). In `analysis.mjs:629-636`, replace the detail read with a bounded/generic status error. Verify that a fake stream cannot be read beyond the cap. Existing follow-up `DIALECTIC-GRID-07-FU-WIRE-HTTP-ERROR-PROMPT-BYTE-BUDGET-20261120-6229DC` already owns the byte-budget subcase: coordinate before any implementation.
2. **Nested content part is not recognized** (low/compatibility): `extractAssistantContent` accepts `item.text` only as a direct string. A `{type:"text",text:{value:"..."}}` envelope falls back safely but loses an otherwise usable advisory. Only support nested shapes if the specific provider contract requires them; then implement explicit, type-tagged `text.value` extraction and reject unrelated object/tool parts. Do not stringify arbitrary objects or recursively discover JSON. `analysis.mjs:574-581`.
3. **JSON-only fallback allocates before checking cap** (medium): `JSON.stringify(await response.json())` precedes `raw.length` guard (`analysis.mjs:638-640`). In a json-only transport with a huge already-decoded object, this is not an effective memory bound. Smallest wire-safe proposal: accept a documented bounded text/stream interface and reject json-only test doubles when size cannot be bounded; alternatively size-check a bounded serialization mechanism while noting `response.json()` itself can already allocate unboundedly. Overlap: existing `DIALECTIC-GRID-07-FU-WIRE-JSON-FALLBACK-PROMPT-20261120-0926EC` and `DIALECTIC-GRID-20261120-DG07-JSON-WIRE-NORMALIZATION-20261120-009CA3`.
4. **Unicode well-formedness is unspecified** (low): a JSON-escaped unpaired surrogate can enter `semanticProvider.summary`. JavaScript permits this, so no exception or data loss was observed; export/render integrations should define whether to retain escaped code units or replace with U+FFFD. If requiring well-formed text, normalize only sanitized provider strings with an explicit stable policy. Existing unicode-parity task `DIALECTIC-GRID-07-FU-WIRE-HTTP-ERROR-PROMPT-UNICODE-PARITY-20261120-80E66C` partially overlaps.

**Fallback safety:** `analyzeGrid` catches provider exceptions, nulls semanticProvider, restores `engine.mode="local"`, and assigns a generic `providerError` (`analysis.mjs:525-535`). All probes retained local cell findings and revision. Error body text was not exposed to reports. This does *not* prove a truly bounded wire read, only report sanitization.

## Exact verification commands/results

Executed in the isolated worktree at the comparison commit:

- `git rev-parse HEAD` → `7f07e440acdb1cd5dc9b975ec1f69b23424e27e5`
- `node --test tests/envelope_shapes_independent.mjs` → **5 pass, 0 fail**.
- `node --test tests/web_analysis_release.mjs` → **5 pass, 0 fail**.
- `node --test tests/*.mjs` → **34 pass, 0 fail**.
- `git diff --stat 25b4265 7f07e44` → comparison modifies `web/analysis.mjs`, release tests and release-review docs; no implementation change in this task.

Independent evidence: `tests/envelope_shapes_independent.mjs`; no real endpoint was reached.

## Overlap and follow-up ownership

Existing queued/draft work already includes byte-budget, timeout/cancel, Unicode parity, JSON wire normalization and JSON-only fallback. Three narrower dispatched verification prompts from this review should own (A) multipart envelope discriminators, (B) error-body *reader invocation* and status disclosure contract, and (C) transport capability/schema ambiguity; do not duplicate source edits or claim the existing byte/Unicode tasks. Each must report integration overlap before suggesting implementation.

### Verified canonical operator dispatch

Command: `chatgpt-ops run agent-prompts/dg07-fu-multipart-discriminators-20261120.md agent-prompts/dg07-fu-error-status-disclosure-20261120.md agent-prompts/dg07-fu-transport-shape-contract-20261120.md --project dialectic-grid --priority 80`.

| Scope | Operator ref | Dispatch outcome |
| --- | --- | --- |
| Multipart discriminators | `52538` | `sent -> running` |
| HTTP status disclosure | `bfdba` | `sent -> running` |
| Transport shape contract | `e9eaf` | `sent -> running` |

These are delivery receipts, **not** review/test completions. Prompt files retain their full recursive contract. Existing overlapping tasks were left untouched.
