# DG07-ENV-ENVELOPE-PROPERTY-20261120-F — transport envelope falsification

- Parent: `DIALECTIC-GRID-DG07-FU-TRANSPORT-SHAPE-CONTRACT-20261120-20261120-E2B2BB`
- Worker OCP: `DIALECTIC-GRID-07-FU-TRANSPORT-ENVELOPE-PROPERTY-PROMPT-20261120-6DDFA0`
- Baseline: `25b4265de3afcd0847f22a4fe389b73e6662857a`
- Compared implementation: `7f07e44`
- Scope: host-only isolated worktree, no original or implementation source edits.

## Reproduction

```sh
git status --short
git log -1 --format='%H %s'
nl -ba web/analysis.mjs | sed -n '530,660p'
git show 7f07e44:web/analysis.mjs | nl -ba | sed -n '550,660p'
node --test docs/release-review/evidence/07-fu-envelope-property.test.mjs
chatgpt-ops status
```

Result: **14 tests, 14 passed, 0 failed**, Node test runner exit 0. All transport responses are fake objects, no requests to real endpoints.

## Classification

| Case | Realistic wire JSON? | Baseline outcome | Contract implication |
| --- | --- | --- | --- |
| Normal choices array and content string | Yes | Accept | Correct |
| Missing choices | Yes | Reject | Correct |
| Null message | Yes | Reject | Correct |
| Numeric primitive choice | Yes | Reject | Correct |
| Nested choices array | Yes | Reject | Correct |
| Sparse choices array | No; serialization turns holes into null | Reject | Fake-only |
| Throwing choices getter | No | Reject by throwing original error | Fake-only |
| Throwing message getter | No | Reject by throwing original error | Fake-only |
| Inherited choices | No | **Accept** | Fake-only trust of prototype properties |
| Own `__proto__` JSON key alongside valid choices | Yes | Accept | No observed pollution; harmless unrelated key |
| Null choices | Yes | Reject | Correct |
| String choice | Yes | Reject | Correct |
| Object with numeric key `choices: {"0": ...}` | Yes | **Accept** | Real wire shape violation |
| Getter returning sparse choices | No | Reject | Fake-only |

## Source evidence and comparison

- Baseline `web/analysis.mjs:559-565`: optional chaining accepts `payload?.choices?.[0]` on objects and prototype chains; no array type guard. Thus numeric-keyed objects pass.
- Baseline `web/analysis.mjs:601-628`: fake `fetchImpl` and `response.json()` are directly trusted, then content is parsed.
- Implementation `7f07e44:web/analysis.mjs:638-642`: text JSON parse, or a `JSON.stringify(await response.json())` compatibility path. This normalizes getters/prototypes and removes inherited choices in json-only fake transports. However numeric-keyed choices remain valid JSON and still pass the same extractor at line 575.
- Implementation `7f07e44:web/analysis.mjs:583-587` removes permissive extraction of embedded JSON and caps provider content; these changes are outside this child's envelope-property ownership.

## Local fallback invariant

- `web/analysis.mjs:517-524`: local report is constructed with `semanticProvider: null`, but provider rejection propagates; the function does **not** return the fresh local report when API analysis fails.
- `web/app.mjs:439-456`: on failure status is shown, button is re-enabled and the existing `analysisReport` binding is unchanged because assignment only occurs after successful await. A prior report therefore remains; for first failure there is no newly committed local report.
- Narrow behavioral invariant: a malformed or accessor-throwing envelope must not become a successful semantic report; previous validated report must not be cleared merely by failure. No code change requested here.

## Recommendation

Add a narrowly placed `Array.isArray(payload?.choices)` guard in `extractAssistantContent` before reading choice zero; optionally require a non-null, non-array object choice/message. This fixes the **wire-representable numeric-key object** shape violation. A separate strict own-property check only matters for fake JS transports on the baseline; the proposed implementation's parse/stringify boundary already removes inherited properties. Preserve useful error propagation and prior UI report retention. No implementation edits performed.

## Follow-up ownership, capacity and overlap

Prior OCP inspection: isolated worktree's `ocp_tasks` returned zero bound tasks (`workflow.configured=false`); that is *not* proof that the source project's full global task registry has no overlapping workers. Existing sibling multipart discriminator work is explicitly excluded here.

Three uniquely identified executable follow-up prompts are preserved:

1. `docs/release-review/evidence/choice-shape-F.prompt.md` — `DG07-ENV-FU-CHOICE-SHAPE-20261120-F1`
2. `docs/release-review/evidence/getter-boundary-F.prompt.md` — `DG07-ENV-FU-GETTER-BOUNDARY-20261120-F2`
3. `docs/release-review/evidence/fallback-state-F.prompt.md` — `DG07-ENV-FU-FALLBACK-STATE-20261120-F3`

Dispatch **not attempted**: `chatgpt-ops status` observed `admission.allowed=false`, resource health `unhealthy`, physical memory 91.56% versus 66% ceiling. Explicit dispatch can bypass soft recommendations, but doing so would violate the task's direction to respect physical fleet capacity. None of the three prompt files is claimed delivered or queued. Retry canonical dispatch after health/capacity recovers, after reviewing active OCP child coverage and the prompts for duplicates. Never use manual browser dispatch.
