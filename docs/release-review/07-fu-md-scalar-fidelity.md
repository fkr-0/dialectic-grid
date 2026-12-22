# DG07 semantic advisory scalar fidelity: baseline vs implementation

## Identity and bounded scope

- OCP task: `DIALECTIC-GRID-SCALAR-FIDELITY-20261120-8F8278`
- Catalog prompt: `dialectic-grid-scalar-fidelity-20261120-8f8278`
- Dispatch attempt: `750ed1bfea3b46d282f946ec264ef627`
- Parent: `DIALECTIC-GRID-DG07-REPORT-SINK-FU-JSON-MARKDOWN-PARITY-2026112-20261120-AE2EE8`
- Baseline: `25b4265de3afcd0847f22a4fe389b73e6662857a`
- Candidate: `7f07e440acdb1cd5dc9b975ec1f69b23424e27e5`
- Fresh isolated worktree: `/home/user/.ws-bridge/worktrees/dg07-md-scalar-fidelity-c-8f8278`
- Host-only deterministic Node execution; provider is an in-memory object. No fetch, network, browser, device, GPU, npm, source edits, or generated build output.
- Owned tracked file: this report only. All fixtures, snapshots, outputs, baseline module copy, and prompt drafts live under `.ws-bridge/evidence/dg07-md-scalar-fidelity-c-8f8278/`.

## Result

**Result: PASS — baseline/candidate parity**

Both pinned revisions passed the same 11 deterministic fixture groups:

| Measure | Baseline | Candidate |
|---|---:|---:|
| Fixture groups | 11 | 11 |
| Advisory arrays exercised | 5 | 5 |
| Advisory items | 22 | 22 |
| Top-level boolean/null/number items replaced by note objects | 8 | 8 |
| Shallow-object scalar properties preserved | 32 | 32 |
| Nested object/array properties omitted | 4 | 4 |
| JSON semantic round-trip | pass | pass |
| Raw Markdown token visibility assertions | pass | pass |
| String pipe escaped in Markdown advisory sink | no | no |
| Non-whitespace C0 in string item survives to Markdown | yes | yes |

The sanitized `semanticProvider` values are deeply equal across revisions. The exported JSON strings are byte-identical (6,785 bytes); the exported Markdown strings are byte-identical (3,385 bytes). Their shared output hashes are:

- JSON export SHA-256: `e10cf96ab846871e78aea0cba34af1d3ebbc115e10f792422877d447fd2f1280`
- Markdown export SHA-256: `bf30d08be24496acc67eebb38f1e57345d5034965ce9825905720a57c993cb1b`

Thus the candidate's stricter provider-result envelope validation does not alter any tested valid scalar or shallow-object semantics. This is a bounded valid-input parity result, not a claim about malformed response handling.

## Fixture coverage and observed semantics

All five semantic advisory arrays were populated: `unsupportedClaims`, `fallacies`, `counterarguments`, `evidenceAssessment`, and `strengtheningSuggestions`.

1. Top-level booleans `true` and `false`, `null`, and a number are each not accepted as standalone text list items. Each becomes a deterministic `{note: ...}` object naming the field and one-based item index.
2. Top-level strings containing escaped quotes are retained as string values.
3. Backslashes are retained in strings and shallow object properties; JSON export escapes them as required by JSON syntax.
4. Pipes are retained semantically in both strings and objects. The Markdown semantic-advisory sink emits raw pipes for both forms; it does not apply the title-only pipe escaping helper.
5. A non-whitespace C0 control (U+0001 through U+0005 across the fixture set) survives in-memory normalization. When the item is a string, Markdown receives the control byte literally. When it is an object property, `JSON.stringify` emits a visible JSON escape such as `\\u0001`.
6. Newline and CR/LF in strings pass through `excerpt`/space normalization as a single ordinary space; the tested object property follows the same normalization.
7. Markdown markers inside top-level string items (for example `**bold**` and backtick-delimited text) remain unescaped in Markdown output. Markers embedded in object properties also remain unescaped within the JSON text emitted as the Markdown list item.
8. Shallow objects retain string, number, boolean, and null properties. Nested object and array properties are silently omitted by the sanitizer. This applies across all five advisory arrays.
9. JSON export round-trips the sanitized semantic object without changing property types, null values, backslashes, quotes, or control characters.

The Markdown checks establish raw token visibility and sink ambiguity only. No CommonMark/GFM parser or rendered browser was invoked, so this report does not claim that a pipe creates a table or assign exact rendered emphasis/code-span nodes. Markdown consumer interpretation is a distinct follow-up.

## Source references and revision comparison

| Concern | Baseline 25b4265 | Candidate 7f07e44 | Observation |
|---|---|---|---|
| Array item sanitizer | `web/analysis.mjs:450-463` | `web/analysis.mjs:450-464` | Same scalar treatment: string via `excerpt`; invalid primitive -> note object; shallow objects copy string/number/boolean/null only, first 20 properties. |
| Provider envelope | `web/analysis.mjs:465-475` | `web/analysis.mjs:466-480` | Candidate adds allowed-key, summary-type, and required-array validation. A valid complete payload in this corpus yields the same sanitized fields. |
| JSON exporter | `web/analysis.mjs:643-646` | `web/analysis.mjs:657-660` | Both use `JSON.stringify(report, null, 2) + "\\n"`. |
| Markdown title helper | `web/analysis.mjs:639-641` | `web/analysis.mjs:653-655` | `markdownText` collapses whitespace and escapes pipes, but is used for the title, not semantic advisory values. |
| Markdown semantic provider sink | `web/analysis.mjs:715-731` | `web/analysis.mjs:729-744` | Same output rule: string values appended as-is; object values appended as `JSON.stringify(item)`; neither is Markdown-escaped. |

The UI consumer is recorded only as a sink distinction, not exercised as a separate UI test: `web/app.mjs:342-357` assigns list values through `li.textContent`; `web/app.mjs:416-430` maps semantic strings directly and object values through `JSON.stringify` before that text-only list path. Candidate and baseline `web/app.mjs` are byte-identical.

## Reproduction

From the candidate worktree root:

```sh
BASE="$PWD/.ws-bridge/evidence/dg07-md-scalar-fidelity-c-8f8278"
git show 25b4265de3afcd0847f22a4fe389b73e6662857a:web/analysis.mjs > "$BASE/analysis-baseline.mjs"

ANALYSIS_MODULE="file://$PWD/web/analysis.mjs" PROFILE=implementation \
  RESULT_PATH="$BASE/implementation-results.json" node "$BASE/scalar-fidelity-fixtures.mjs"

ANALYSIS_MODULE="file://$BASE/analysis-baseline.mjs" PROFILE=baseline \
  RESULT_PATH="$BASE/baseline-results.json" node "$BASE/scalar-fidelity-fixtures.mjs"
```

A separate Node comparison used strict semantic equality for `semanticProvider` and exact byte equality for both JSON and Markdown exports. Both assertions passed. The fixture script invokes `analyzeGrid` with a local synthetic provider object; it does not construct `createOpenAICompatibleProvider` or invoke a transport accessor.

## SHA-256 evidence

| Artifact | SHA-256 |
|---|---|
| Candidate `web/analysis.mjs` | `3a2ac5de0c09c6eff436cbce2c9cb14a33b636e84c15d2dc3fa3517054ec57e9` |
| Baseline `web/analysis.mjs` copy | `9d6b96d5474416766125f3b5e5e25a5873a73a0c125e8086223b1c60afc5466c` |
| Candidate `web/app.mjs` (same as baseline) | `f6589b733e18a1b4907f09e442f03dbff37cafd0f708af7cead8ccb536995dc4` |
| Fixture script | `d836eecdb9285057b09bb8f0298e599d7e4be85c9e866053ea17eb7f23455016` |
| Implementation result envelope | `c5225b376a17bb9289cdb5425cefce0c30ec240230499b5a9898f1e64514511f` |
| Baseline result envelope | `cb8737020dcb61bebefa4baff5a7599727613f854a545dab4e3d4afb11800253` |
| Child prompt A | `77559ad243666892aa49e19d026097093d50bf2aad67d77fab3bee90e1ca7f36` |
| Child prompt B | `8df14d5dfa73ac3e774a5fc693f6faf8d072a05d13e576b8fa949715a9c948a3` |
| Child prompt C | `bb82b582502e030634f8b0c6a63de3bff75ebb4dd5742108d9d19fbc3b519eb9` |

The two result-envelope hashes differ because their metadata contains `profile: baseline` versus `profile: implementation`; the actual exported report strings compared inside those envelopes are byte-identical.

## Findings and boundaries

- Valid scalar fidelity and JSON semantic shape are unchanged between the pinned revisions.
- Markdown is not a lossless/safe plain-text rendering of semantic advisory data: Markdown markers remain active, pipes remain raw, and non-whitespace C0 controls can enter the Markdown byte stream literally.
- Object entries are more visibly self-delimiting because they are JSON text; this does not neutralize Markdown markers inside JSON string values.
- The app's current `textContent` sink is materially different from Markdown export: it treats the provided value as text, not markup. This task did not attempt a DOM/XSS suite.
- No source edits were made. No application transport accessor, history, Unicode-wire, project browser/UI, hardware, CI, release, or deployment path was exercised. The required ABC operator delivery used the configured browser fleet; no project web-app/browser workflow was opened or tested.
- The isolated worktree was clean before evidence creation; the original dirty project checkout was not modified.

## Follow-up prompt preservation and dispatch status

Three distinct, executable OCP prompt files are preserved under `.ws-bridge/evidence/dg07-md-scalar-fidelity-c-8f8278/children-prompts/`. They separately own (A) real Markdown grammar/rendering interpretation, (B) the extended C0 matrix, and (C) the textContent-versus-Markdown consumer seam. Each contains the full recursive delegation contract verbatim and a concrete evidence path; no unresolved TASK-ID tokens remain.

| Follow-up | Catalog revision | Dispatch attempt | Outcome |
|---|---:|---|---|
| A — `DIALECTIC-GRID-DG07-MD-TOKEN-RENDER-20261121-8F8278-A` | 2 (CAS correction after the first pre-render placeholder failure) | `9cd0253401b2418e8f540914f7fa9101` | ABC target `88F17A6099AB1250D1AE743B3D3C8F0A`, route `fleet/chatgpt/0@182`; dispatched and started, then terminal `blocked_retriable` because the tab completed without a worker checkpoint. Transcript SHA-256 `6af74f53db77719bf7da08d589b94e1f77114db25b951c32308d6b38a2399eab`; transcript reports `response_complete: false` and only a partial opening response. No child result artifact. |
| B — `DIALECTIC-GRID-DG07-MD-C0-MATRIX-20261121-8F8278-B` | 1 | `1e1a9fdfc5594b6280ed9e2021143f6a` | ABC target `651931EAE2B7C752E9FF49AEE9146B90`, route `fleet/chatgpt/0@182`; OCP dispatch confirmed, then terminal `blocked_retriable` for no worker checkpoint. Transcript SHA-256 `f8e3fcde74720b781566796e8c1e51966ba7061131820cacc0409641d37d8dcb`; transcript is incomplete and provides no test evidence. No child result artifact. |
| C — `DIALECTIC-GRID-DG07-UI-SINK-CONSUMER-PARITY-20261121-8F8278-C` | 1 | `b682e522f3104e9fa25af3c756980615` | Fail-closed before delivery: `delivery_confirmed: false`, `dispatch_failure_stage: pre-delivery`. Exact error: `ABC RPC remote error: fleet chatgpt/0 requires 1 safe target removals to heal window 774437957 but only 0 non-active targets are proven recyclable; refusing destructive mutation`. Task remains queued with the failure and predelivery-retry evidence; no target/route assigned. No retry or cleanup was attempted. |

The first A dispatch was rejected before delivery because the prompt contained `<TASK-ID>`. The prompt was then updated with compare-and-swap from catalog revision 1 to revision 2, and `task render` was verified before the successful ABC allocation. The B dispatch CLI wrapper timed out at 60 seconds, but subsequent OCP task inspection confirmed its dispatch receipt and terminal liveness classification; it was not sent again. A and B are **delivery attempts, not completed child work**: both have empty checkpoint references and no worker-produced artifacts. C is the exact fleet-capacity fail-closed case. The three fully identified prompt files are preserved as requested; no manual tab removal, slot rebinding, browser cleanup, or alternate dispatch path was used.
