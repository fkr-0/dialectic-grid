# DG05 C2-B — append rejection atomicity and new-write validator

- OCP: `DIALECTIC-GRID-DG05-C2-APPEND-ATOMICITY-20261120-20261120-6396F3`
- Child identity: `DG05-FU-TIMESTAMP-C2-ATOMICITY-20261120-B`
- Parent: `DIALECTIC-GRID-DG05-FU-TIMESTAMP-20261120-C2-20261120-6AE514`
- Scope: host-only, exclusively this report; no source edits, network, CI, deployment, Git mutations or other report writes.
- Pinned/observed HEAD: `25b4265de3afcd0847f22a4fe389b73e6662857a`; Node `v26.13.1`.
- Inputs: [05-export-budget.md](05-export-budget.md) SHA-256 `4ab17625d386f382948e56276f6653fc10372aaace0408c1ff3254919b04155a`; [05-timestamp-seam.md](05-timestamp-seam.md) SHA-256 `bc42bd0ab4ac3c90fb23a731f9080eb57ce75d3a035602dab752244304df139d`; `web/core.mjs` SHA-256 `aed52097088807db32a573003df0bc26e057a8caef068c64059b5efbe567d313`.

## Source-level sequencing

`GridWorkspace.create` constructs a private grid and appends the initial audit entry before returning the workspace (`web/core.mjs:172-191`). If append fails, no workspace escapes. `editCell` validates fields, computes the proposed record, awaits `#audit.append`, then changes the cell and revision (`:207-224`). `resize` builds the next grid, awaits the append, then replaces the grid (`:226-244`). `AuditTrail.append` validates timestamp, author, description and change, computes its SHA-256, then pushes the frozen record (`:128-150`). The observed rejection paths therefore leave both state and provenance untouched. This does not prove atomicity against exceptional asynchronous hash failures, concurrency, or future code paths.

## Reproducible bounded probes

All commands run from the repository root with `projmgrauth.run_workspace_command`, exit code 0. Verification commands:

```sh
node --version
git rev-parse HEAD
git status --short
```

Observed: `v26.13.1`; pinned SHA as above; only pre-existing untracked paths `agent-prompts/`, `bridge.yml`, `docs/release-review/`, `docs/reviews/`, `prompts/`.

The following independent Node fixture (in-memory, no generated files) reproduces the rejection tests:

```sh
node --input-type=module -e '
import {GridWorkspace} from "./web/core.mjs";
const good="2026-11-20T12:34:56.789Z";
const bad=["2026-13-01T00:00:00.000Z","2026-11-20T25:00:00.000Z","x".repeat(64),"x".repeat(65),""];
const w=await GridWorkspace.create({rows:1,columns:1,author:"fixture",timestamp:good});
const state=()=>JSON.stringify({grid:w.snapshot(),tip:w.chainTip,provenance:w.provenance()});
for(const [op,run] of [
  ["edit",t=>w.editCell(0,{thesis:"new",antithesis:"",synthesis:""},{author:"fixture",timestamp:t})],
  ["resize",t=>w.resize(2,2,{author:"fixture",timestamp:t})]
]) for(const t of bad) {
  const before=state(); let error="NONE";
  try {await run(t)} catch(e) {error=e.message}
  console.log(JSON.stringify({op,length:t.length,error,unchanged:state()===before,revision:w.snapshot().revision,records:w.provenance().length,tip:w.chainTip}));
}
'
```

Observed: **10/10 rejected**, **10/10 unchanged**; each has revision `0`, provenance length `1`, tip `e340e8c582e363a9b374a7be6ce020c8f94ce2433f185e2cae54c01f5bfde325`. Invalid month and hour fail with `audit timestamp must be ISO-8601 compatible`; `x` repeated 64 fails at parser, 65 at `audit timestamp exceeds 64 characters`; empty input at `audit timestamp is required`.

Additional in-memory probes, same `node --input-type=module -e` pattern:

```js
import {GridWorkspace} from "./web/core.mjs";
const base="2026-11-20T00:00:00.000Z";
for(const n of [39,40,41]) {
  const t=base+" ".repeat(n);
  console.log(t.length,Date.parse(t));
  try {await GridWorkspace.create({rows:1,columns:1,timestamp:t,author:"fixture"});}
  catch(e) {console.log(e.message);}
}
const w=await GridWorkspace.create({rows:1,columns:1,timestamp:base,author:"fixture"});
await w.editCell(0,{thesis:"A",antithesis:"",synthesis:""},{author:"fixture",timestamp:base});
await w.resize(2,2,{author:"fixture",timestamp:base});
console.log(w.snapshot().revision,w.provenance().length,w.chainTip,await w.verify());
```

Observed: 63 and 64 code units each yield `NaN` and parser error; 65 yields length error. Valid edit and resize yield revisions 1 then 2, record counts 2 then 3, chain tips respectively `db1ce718a027229ecb195382e4f397efd2cd3e7bd2f1871029d01d756f38c308` and `b1b599a8a5b8488e9bf56c4c21ef802c094e4002e53f6c6b5530ed10e2bbd73c`, `verify()===true`. Repeating unchanged edit and same-dimension resize with `timestamp:"invalid"` returned `false` and changed nothing: no-op operations never invoke append.

Create + verify with fixed `author:"fixture"`, 1×1: canonical `2026-11-20T12:34:56.789Z` accepted, canonical roundtrip true, tip `e340e8c582e363a9b374a7be6ce020c8f94ce2433f185e2cae54c01f5bfde325`. Legacy noncanonical strings accepted and verified: invalid leap-day `2025-02-29T00:00:00.000Z` tip `beed6b2fdf30303c558e5768c1388d0da161683151015866ae0af3bf27691bc9`; `2026-11-20T24:00:00.000Z` tip `f4304bf36f2647c3282aa4ade25e5ffe4be0b1be366b467eb31bac85df026649`; `2026-11-20T13:34:56.789+01:00` tip `df30ea9ba3a98cd38163d718a0bc6f848ca8f03f54c820693d49f837f14fa73b`. All three fail canonical roundtrip.

## Strict new-write-only acceptance contract (proposal, not implemented)

Define `validateNewTimestamp(t)` for append calls only:

1. Require a string exactly matching `/^\\d{4}-\\d{2}-\\d{2}T\\d{2}:\\d{2}:\\d{2}\\.\\d{3}Z$/`, 24 UTF-16 units; reject NUL, whitespace, offsets, missing timezone, seconds/fraction variants. Reject rather than normalize explicit caller input.
2. Require finite `Date.parse(t)` and `new Date(Date.parse(t)).toISOString() === t`; catches leap/day overflow (including 2025-02-29), 24:00, and other normalized dates. Catch `RangeError` if conversion fails. Keep omitted timestamp default `new Date().toISOString()`.
3. Apply to `AuditTrail.append` so create, changed edit and changed resize share validation. Keep `AuditTrail.verify` and `fromRecords/importDocument` on current legacy v1/v2 compatibility semantics with original hash preimages unchanged.
4. Acceptance fixtures: canonical leap `2024-02-29T00:00:00.000Z` passes; invalid `2025-02-29`, month 13, day 32, hour 24/25, offsets, zone-less, RFC date, epoch-like `"0"`, 63/64/65-unit candidates, empty, nonstring fail; literal canonical timestamps pass after import/re-export; all rejected create return no workspace and all rejected changed edit/resize preserve `snapshot()`, revision, `chainTip`, `provenance()` and `verify()` success.
5. Explicitly decide no-op semantics: no append means invalid timestamp is ignored today. Test/document this intentionally, or validate options before the no-op early return if API semantics require rejection regardless of mutation. Do not surprise existing callers without a compatibility decision.
6. Re-import historical noncanonical v1/v2 fixture records unchanged and compare exact SHA-256 chain tips. Do not apply the strict check during legacy import or audit verification.

## Uncertainty and next tasks

Only installed Node v26.13.1 was exercised; browser engines, other Node versions, race conditions, digest rejection injection and cross-process crash consistency remain unproven. Date.parse behavior and timezone-independent acceptance of noncanonical legacy forms are not portable guarantees. This report has no production edits or runtime-dependent performance claims.

- Independently test no-op options validation, including future audit policy and the API compatibility decision.
- Falsify 64-unit Date.parse acceptance with a bounded grammar/fuzz corpus across runtimes, without relaxing the 24-unit canonical validator.
- Write prospective strict-validator unit tests in an isolated branch only after explicit implementation authorization, preserving legacy fixture hashes.
