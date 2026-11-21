# DG07 HTTP-200 local replacement and provenance

- OCP: `DIALECTIC-GRID-DG07-REPORT-SINK-FU-LOCAL-REPLACEMENT-20261120-B-20261120-53CCC3`
- Identity: `DG07-REPORT-SINK-FU-LOCAL-REPLACEMENT-20261120-B`
- Baseline: `25b4265de3afcd0847f22a4fe389b73e6662857a`
- Candidate: `7f07e44`
- Scope: host-only, isolated managed worktree `/home/user/.ws-bridge/worktrees/dialectic-grid-ca897bfa`; no network request, browser, GPU, npm, device, deployment, source mutation.
- Date: 2026-11-20

## Reproducibility

`git show 25b4265:web/analysis.mjs` and `git show 7f07e44:web/analysis.mjs` provide the exact modules. The host-only Node harness loaded each using `execFileSync("git",["show",rev+":web/analysis.mjs"])` and `import("data:text/javascript;base64,"+Buffer.from(source).toString("base64"))` under `node --input-type=module -e`. No checkout file was changed. Invoke `analyzeGrid(snapshot,{provider,now:()=> "fixed"})` with `createOpenAICompatibleProvider({endpoint:"https://example.invalid/v1",model:"fake",fetchImpl:async()=>({ok:true,status:200,...fakeAccessors})})`. Snapshot: 1×1, revision 0, thesis "Everyone knows all solutions are perfect.", antithesis "The claim needs testing.", empty synthesis. Each revision gets the ten cases below in order; separate local-only report serves as deterministic comparison. Valid advisory has all six required fields and summary `GOOD_SENTINEL`.

The response accessor variants are constructible without any real HTTP: `text:async()=>"{invalid"`, `text:async()=>{throw Error("text sentinel")}`, `text:null`, `json:async()=>goodEnvelope`, `json:async()=>({bad:true})`, `json:async()=>{throw Error("json sentinel")}`, `json:async()=>null`, omitted `json`, and omitted `text` as indicated below.

## Observed matrix

| # | Fake HTTP-200 response | 25b4265 | 7f07e44 | Candidate semanticProvider | Local cells/totals equal local-only |
|---|---|---|---|---|---|
| 1 | valid JSON accessor, invalid text accessor | hybrid advisory | local replacement | null | yes |
| 2 | repeat invalid text + valid JSON | hybrid advisory | local replacement | null | yes |
| 3 | throwing text + valid JSON | hybrid advisory | local replacement | null | yes |
| 4 | null text + valid JSON | hybrid advisory | hybrid advisory | GOOD_SENTINEL | yes |
| 5 | malformed JSON envelope, invalid text | throws assistant-content error | local replacement | null | yes |
| 6 | throwing JSON accessor, invalid text | throws JSON accessor error | local replacement | null | yes |
| 7 | null JSON accessor, invalid text | throws assistant-content error | local replacement | null | yes |
| 8 | missing JSON accessor, valid text envelope | throws missing-json-function error | hybrid advisory | GOOD_SENTINEL | yes |
| 9 | valid JSON accessor after failures, invalid text | hybrid advisory | local replacement | null | yes |
| 10 | malformed envelope after valid advisory | throws assistant-content error | local replacement | null | yes |

Counts: 10 baseline calls: 5 returned, 5 threw. 10 candidate calls: 10 returned, 8 local replacements and 2 hybrid advisories. Local cells/totals comparison: 20/20 identical. Candidate replacement `providerError`: `Remote analysis unavailable; local results preserved (invalid response or connection failure).` (92 characters), with `engine.mode="local"`. Error strings `text sentinel` and `json sentinel` were not propagated in replacement reports.

## Serialization and provenance

Candidate local-replacement objects are freshly constructed per `analyzeGrid` call, carry `semanticProvider:null`, and contain no prior `GOOD_SENTINEL` advisory in the observed return values. The test order included failed→valid and valid→failed transitions. The absence of stale advisory in `analysisReportToJson` and `analysisReportToMarkdown` was **not separately asserted by the run**; the serialization claim remains inferred from per-invocation fresh objects and serializer source and needs its own explicit test.

The candidate checks response `text()` first when callable, before considering `json()`. A successful HTTP status does not force acceptance of a valid JSON accessor. With `text:null`, the JSON fallback succeeds. This is an observed transport-precedence change, not evidence of a remote server defect.

## Interpretation

- **Observed:** HTTP-200 malformed/unavailable text can produce a bounded local report with unchanged local cells/totals; baseline propagates some failures.
- **Observed:** a valid JSON accessor is ignored when `text()` exists and returns invalid content or throws.
- **Observed:** no response diagnostic literal appears in the candidate local `providerError`.
- **Inferred/untested:** exact renderer/serialization staleness and the cross-invocation behavior of a stateful reused fetch implementation. This matrix used new mock response objects per invocation.
- **Boundary:** fake responses only, no real Fetch `Response` body-consumption, browser, or remote endpoint qualification.

## Independent follow-up candidates

Three narrowly scoped verifications remain worthwhile, subject to OCP deduplication and physical capacity: (1) explicit JSON/Markdown serialization sentinel absence after valid→invalid calls; (2) valid JSON accessor versus throwing/invalid text precedence with shared one-shot response objects; (3) response text type coercion/non-string and oversized text boundaries. Do not modify original or candidate source, and inspect neighboring OCP tasks before dispatch.
