# DG07 pre-export serializer provenance (4BB2C1-D)

Task: DIALECTIC-GRID-07-FU-PREEXPORT-REPORT-PROVENANCE-4BB2C1-PROMPT-20261121-8228D8

## Scope and limits

Host-only isolated worktree at pinned baseline `25b4265de3afcd0847f22a4fe389b73e6662857a`. Candidate `7f07e44` loaded from its Git object without editing product source. The requested parent document `docs/release-review/07-fu-history-error-preexport-verification.md` is absent from both pinned Git revisions, so parent conclusions could not be adopted as evidence. No browser was exercised. The harness models the exact assignment-after-await semantics in `web/app.mjs`; it does not execute DOM events, downloads, or the status function.

## Source attribution

- Baseline `web/app.mjs:439-457`: assignment occurs only after `await analyzeGrid(...)`; catch updates status but does not null the retained `analysisReport`.
- Baseline `web/app.mjs:459-468`: exports read the retained `analysisReport` and invoke actual serializers.
- Baseline `web/analysis.mjs:477-530`: local report is constructed before awaiting provider; rejected provider propagates.
- Candidate `7f07e44:web/analysis.mjs`, diff around baseline line 527: provider errors are caught, `semanticProvider` cleared, `providerError` added, engine mode reset to `local`, and report returned.
- `web/analysis.mjs:643-650`: JSON serialization via pretty `JSON.stringify` plus newline; Markdown is independently built from selected fields and ends with newline.

## Reproduction

```sh
node docs/release-review/07-fu-preexport-serializer-provenance-4bb2c1.mjs
```

Four deterministic cases: baseline/candidate × second provider success/rejection. Each first produces an authentic local `analyzeGrid` report at revision 73, then holds a second hybrid result behind a deferred promise, serializes the retained sink before settle, and settles to valid structured provider content or an Error. No stub serializers. Deterministic clock and adversarial-but-valid content (pipes, Unicode, line breaks, Markdown markup, URL, object-array provider item). SHA-256 below is over exact UTF-8 serialized bytes.

| Revision / second attempt | Outcome | Sink retained after settle? | JSON SHA-256 | Markdown SHA-256 | Bytes JSON / MD |
|---|---|---|---|---|---|
| baseline success | resolved | no | `c46ff5b9a523e7523bca6540948001849c476e03b9183b35183df521f4d01816` | `c3f3d6fa40326947b0511edadf41fc7c6b2f8bd25d32462620a9b14548355252` | 6232 / 2808 |
| baseline rejection | rejected | yes | `756c8e86f2ef8ea4e20560e7009b64913bd1b76b3007f431e7db6990918ddea0` | `665209e02d908bf7b35e208febd4deae17699b86bda9d35259fd1b9a317ee14e` | 5953 / 2662 |
| candidate success | resolved | no | `c46ff5b9a523e7523bca6540948001849c476e03b9183b35183df521f4d01816` | `c3f3d6fa40326947b0511edadf41fc7c6b2f8bd25d32462620a9b14548355252` | 6232 / 2808 |
| candidate rejection | resolved | no | `7bd51eedd798b4a567e2ef429fa0588c18aaa6ff5e8a6bf0d3d3b4e3893e6aa4` | `82c777bd022c7b7548ca808f1983a2c5ee83d49d1025220384fb369f14b855cf` | 6070 / 2662 |

All four pending stages use identical local report bytes: JSON `756c8e86f2ef8ea4e20560e7009b64913bd1b76b3007f431e7db6990918ddea0`; Markdown `665209e02d908bf7b35e208febd4deae17699b86bda9d35259fd1b9a317ee14e`. Both serializers append trailing LF.

## Observed versus inferred

Observed: success parity; baseline rejection preserves old sink; candidate rejection commits fresh local report with `providerError`; all four exports still report grid revision 73; engine mode is `hybrid-api` only for successful second provider analysis, otherwise `local`. Candidate failure changes JSON and Markdown hashes, although Markdown byte length remains 2662 because Markdown excludes `providerError` and includes the updated generatedAt timestamp. JSON is longer due to providerError.

Inferred from source, not DOM-tested: exporting after baseline failure can overwrite the visible failure status with an export-success status, while the exported artifact is the old report. Candidate status switches to local-success after caught provider error, despite provider failure. A true UI test would need DOM/download instrumentation outside this scope.

## Follow-ups and ownership

Neighbor tasks already cover status precedence and pending-export timing; do not duplicate these. Separate verification should investigate (1) Markdown adversarial text rendering and provenance integrity, (2) candidate providerError JSON versus Markdown disclosure asymmetry, and (3) revision change between first success and failed second attempt. All must remain host-only and independently checkpoint evidence.

## Operator capacity handoff

The three uniquely scoped, complete canonical operator prompt files were preserved at `prompts/20261121-dg07-8228d8-{markdown-adversarial,json-markdown-error-parity,revision-freshness}.md`. `chatgpt-ops status` observed admission `allowed=false` (`ops rate is overrun`, 1042 ops/5m versus target 950), 5/5 fleet windows at 16/16 tabs, and 25 running workers. Because no physical capacity was free, no dispatch was attempted; this is **not** a claim of delivery. The operator should recheck status/capacity, then run these exact files once with `chatgpt-ops run ... --project dialectic-grid` when capacity is available, checking task identity before any retry. Do not expand the fleet or clean occupied resources as part of this review.

Evidence artifact SHA-256: harness `15ee3a28d6444851b800cce0ac9c35bda9951a0da164e3f76b33821846a38bf3`; report `7794db7df4076bce800b78bbee597bcd13e5c481459b9a2ee20306253bcef501` before this appended operator note.