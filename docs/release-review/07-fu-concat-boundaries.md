# DG07 multipart concatenation boundaries — independent falsification

- Durable OCP: `DIALECTIC-GRID-07-FU-CONCAT-BOUNDARIES-20261120-1638A0`
- Parent: `DIALECTIC-GRID-DG07-FU-MULTIPART-DISCRIMINATORS-20261120-20261120-396034`
- Baseline: `25b4265de3afcd0847f22a4fe389b73e6662857a`; implementation read at detached `7f07e44`.
- Scope: host-only isolated worktree; no production endpoints, source edits, deployments or device activity.

## Finding

**Confirmed permissive concatenation** at `web/analysis.mjs:574-580`: every array element with a string-valued `text` property contributes to an unseparated `join("")`; other members silently contribute the empty string. There is no declared part discriminator, JSON document framing, or boundary verification. Parsing (`583-588`) validates only the joined result as JSON; sanitization (`456-475`) validates its final object schema. A syntactically valid result can therefore arise from individually incomplete parts, and a string value may cross an arbitrary part boundary. This is a concrete response-integrity ambiguity, **not** proof that real models send malicious parts.

## Fake-fetch matrix (exact returned `semanticProvider.summary`)

| Case | Result | Interpretation |
| --- | --- | --- |
| split-token | `"split-token"` | Accepted JSON key split within token |
| adjacent-documents | `null` | Two complete adjacent documents rejected |
| string-fusion | `"good"` | Two string fragments `go` + `od` silently merge |
| empty-leading-trailing | `"empty"` | Empty parts ignored |
| permuted-token-parts | `null` | Wrong-order fragments rejected |
| permuted-independent-whitespace | `"space"` | Whitespace order accepted |
| ignored-nontext-part | `"kept"` | Interposed image-shaped part silently skipped |
| split-array-delimiters | `null` | Malformed completed JSON rejected |
| split-escape-sequence | `"a b"` | Split JSON escape accepted; normalized summary whitespace |
| complete-first-plus-empty | `"first"` | Completed object followed by empty part accepted |

Every case retains `report.grid.populatedCells === 1`, including those with a null semantic-provider summary. The nulls are fallback, not successful semantic acceptance. `analyzeGrid` catch/fallback preserves local results.

## Minimal explicit grammar recommendation

1. Accept a sole string `message.content` as one complete JSON document.
2. For an array, accept **exactly one** explicitly declared text part (`{type:"text",text:string}`); reject zero/multiple text parts and every non-text part. Parse that one text value as a complete JSON object. If multi-part streaming is genuinely supported, specify a separate typed, ordered framing contract with authenticated/validated chunk sequence and explicit reassembly, rather than implicit concatenation.
3. Require exactly one top-level object with existing schema validation and size limit. Errors must keep local analysis visible and must not surface raw provider material in the UI.

This conservative grammar deliberately rejects legitimate split-token streams unless a real documented transport contract justifies them.

## Reproduction and preservation

```sh
git switch --detach 7f07e44
node --test evidence/dg07-concat-boundaries.test.mjs
node --test tests/web_core.mjs
git diff --check
```

- Isolated evidence test: **10/10 passed** (after correcting two erroneous test expectations); `node --test tests/web_core.mjs`: **24/24 passed**; `git diff --check`: passed.
- A first evidence run was 8/10 due to test-construction errors, not parser regressions: string-fusion omitted a prefix; split-escape expected raw newline though summary sanitization normalizes whitespace. Both corrected; final run 10/10.
- Overlap: source/main untouched; only this report, evidence test and three isolated follow-up prompt files added to detached worktree. No source fix claimed.

## Operator capacity and follow-ups

`chatgpt-ops inspect --json` reported admission `allowed:false`, `reason:"resource health policy blocks admission"`, host memory **79.81%** versus **66%** ceiling, with 29 working tasks in `chatgpt-ops ps` (snapshot 2026-11-20). Therefore three distinct dispatches are **not claimed**. No capacity bypass, tab cleanup, or blind retry attempted.

Prepared fully specified prompts under `evidence/followup-prompts/`:

1. `dg07-concat-typed-parts-20261120-a.md`
2. `dg07-concat-unicode-boundary-20261120-b.md`
3. `dg07-concat-ui-integration-20261120-c.md`

After resource health recovers, recheck task/catalog identity and capacity, then use canonical `chatgpt-ops run` on the three exact files; verify OCP receipts independently. Do not equate queued/dispatched with completed.

