# Timestamp seam — DG05-FU-TIMESTAMP-20261120-C2

Scope: host-only, no production changes, HEAD `25b4265de3afcd0847f22a4fe389b73e6662857a`, Node `v26.13.1`, host TZ `CET` (Europe/Berlin). Parent: [05-export-budget.md](05-export-budget.md). This report owns timestamp only; Unicode and history scale are separate owners.

## Code boundary

- `web/core.mjs:128-155`: `AuditTrail.append` and `verify` accept nonblank timestamp strings of at most 64 JavaScript code units if `Date.parse` is not NaN. They never compare the original text to `new Date(parsed).toISOString()`.
- `web/core.mjs:68-84,138-147`: SHA-256 is over `JSON.stringify` of ordered record fields, including **literal original timestamp**; `TextEncoder` supplies UTF-8.
- `web/core.mjs:172-183,207-242`: create/edit/resize append; `importDocument` invokes audit verification and replay. `exportDocument` generates a fresh canonical `exportedAt`, unrelated to the historical timestamp preimages.
- `web/core.mjs:155-169`: JSONL verifies the chain; it does not normalize timestamps.

## Observations

Ran a bounded one-record create/import/verify matrix and a two-record create+edit/tamper matrix in the installed host runtime. Representative results:

| Input | Date.parse result, UTC | Append | Import + verify | Canonical roundtrip |
| --- | --- | --- | --- | --- |
| `2026-11-20T12:34:56.789Z` | same | yes | yes | yes |
| `2026-11-20T13:34:56.789+01:00` | `12:34:56.789Z` | yes | yes | no |
| `2026-11-20T12:34:56.789` | `11:34:56.789Z` (CET) | yes | yes | no |
| `2026-11-20` | `00:00:00.000Z` | yes | yes | no |
| `2026-11-20 12:34:56` | `11:34:56.000Z` | yes | yes | no |
| `Fri, 20 Nov 2026 12:34:56 GMT` | `12:34:56.000Z` | yes | yes | no |
| `2024-02-29T00:00:00.000Z` | same | yes | yes | yes |
| `2025-02-29T00:00:00.000Z` | `2025-03-01T00:00:00.000Z` | yes | yes | no |
| `2026-11-20T24:00:00.000Z` | next midnight | yes | yes | no |
| `2026-13-01T00:00:00.000Z` | invalid | no | n/a | no |
| `2026-01-32T00:00:00.000Z` | invalid | no | n/a | no |
| `2026-11-20T25:00:00.000Z` | invalid | no | n/a | no |
| `2026-1-2`, `0` | accepted, local/legacy parsing | yes | yes | no |
| canonical timestamp + 40 spaces (64 units) | invalid | no, parse | n/a | no |
| canonical timestamp + 41 spaces (65 units) | invalid | no, length | n/a | no |
| empty string | invalid | no, required | n/a | no |

For two-record edit with a common canonical creation timestamp, the edit-record hashes observed were:

- canonical: `b78a6e571a3f91590bf27c0af491ba68037d428f53687d6a5a5e7dab05365d5e`
- +01:00 offset: `747a3a4940db7092674797f3191b9e94476bc9fd2399d5e3a9be1c4627566dbc`
- invalid 2025 leap date: `febe90a59de444ad8267ee4e1ae484517a6236611a606a9c1e78351210e46610`
- timezone absent: `e63e33e2dd0916e1702922f8d18a5906bfba02df77b862a968f436964b221f13`

All four append/edit records imported and verified. Replacing timestamp text in the offset, invalid leap and zone-absent records without recomputing hash failed `audit record 2 hash mismatch`. Replacing canonical with the identical string naturally passed. No persisted data was modified.

## Reproduction

From repository root:

```sh
node --version
date +%Z
node --input-type=module -e 'import {GridWorkspace} from "./web/core.mjs"; for(const t of ["2026-11-20T12:34:56.789Z","2026-11-20T13:34:56.789+01:00","2026-11-20T12:34:56.789","2025-02-29T00:00:00.000Z","2026-13-01T00:00:00.000Z"]){try{const w=await GridWorkspace.create({rows:1,columns:1,author:"t",timestamp:t});const d=await w.exportDocument();const i=await GridWorkspace.importDocument(d);console.log(JSON.stringify({t,parsed:new Date(Date.parse(t)).toISOString(),canonical:new Date(Date.parse(t)).toISOString()===t,hash:w.chainTip,imported:await i.verify()}))}catch(e){console.log(JSON.stringify({t,error:e.message}))}}'
node --test tests/web_core.mjs
```

The first full matrix additionally tested space/RFC forms, valid leap date, 24:00/25:00, day 32, short/epoch forms, and 64/65 unit text. Commands are host-runtime observations, not browser or alternate-runtime compatibility evidence. Hash values in the table above refer to a *two-record edit* fixture, whereas this shortened reproduction prints a *one-record creation* hash.

## Backward-compatible policy proposal (not implemented)

1. **New writes only**: require a string matching `/^\d{4}-\d{2}-\d{2}T\d{2}:\d{2}:\d{2}\.\d{3}Z$/` and `new Date(Date.parse(value)).toISOString() === value` after a finite parse. Default timestamp remains `new Date().toISOString()`. This excludes offsets, zone-less, non-ISO dialects, impossible calendar dates, 24:00, and abnormal 4-digit year overflow. Explicit caller-supplied noncanonical strings should be rejected with an actionable error, **not** silently rewritten.
2. **Existing imports/verifications**: preserve the current legacy acceptance for v1/v2 record fields and historical hashes, including odd but accepted timestamps. Avoid normalizing or rehashing historical records. If a stricter import is desired, add an explicitly versioned migration with integrity evidence.
3. Share the strict validator across all new append paths (create/edit/resize and any future multiplayer append), while keeping legacy verification separate. Test that rejected edits do not change revision, chain tip or grid state.
4. Independently test alternate host TZ and browser engines before claiming portability. `Date.parse` on zone-less/non-standard strings is implementation/timezone-sensitive; a historical record accepted here could be rejected elsewhere even with a valid SHA-256.

## Narrow follow-ups

- C2-A: independently prove timezone-dependent parse acceptance and legacy import parity across `TZ=UTC`, `Europe/Berlin`, and `America/New_York` on the same Node build; preserve hashes.
- C2-B: test append failure atomicity, edge-case strict validator and full create/edit/resize paths in an isolated fixture; produce policy-grade acceptance tests only, no source edits.
- C2-C: verify JSONL/document export-import hash equivalence, tamper classification, and cross-engine portability risk; keep explicit uncertainty when browser engines are unavailable.

No production code, CI, network, push, merge or deployment was touched.
