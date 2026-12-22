# DG07 History Recovery B — corrupt bootstrap

Task: `DIALECTIC-GRID-DG07-HISTORY-RECOVERY-B-CORRUPT-BOOTSTRAP-20261121-21D11F`

## Verdict

**12 deterministic Node host-runtime cases pass** on pinned baseline `25b4265de3afcd0847f22a4fe389b73e6662857a`. Candidate `7f07e440acdb1cd5dc9b975ec1f69b23424e27e5` has byte-identical `web/app.mjs` and `web/core.mjs` (SHA-256 below); therefore this specific tested source implementation is identical in both revisions. Candidate test invocation itself was not run from a separate checkout.

- `web/app.mjs` SHA-256: `f6589b733e18a1b4907f09e442f03dbff37cafd0f708af7cead8ccb536995dc4` (both)
- `web/core.mjs` SHA-256: `aed52097088807db32a573003df0bc26e057a8caef068c64059b5efbe567d313` (both)
- `tests/07-history-recovery-b-corrupt-bootstrap.mjs` SHA-256: `8fbbc99b9bffbd65431ec08eef6d2bfb1e704ee52a82f58170c77668bdfacc97`

## Exact source evidence (both pins)

- `web/app.mjs:24`: storage key `dialectic-grid:web-v2:recovery`.
- `web/app.mjs:484-490`: `persistWorkspace` writes only after `workspace.exportJson()`, catches write/export errors, returns boolean.
- `web/app.mjs:769-775`: startup setup and recovery error initialization.
- `web/app.mjs:776-788`: getItem, truthy guard, JSON.parse, `GridWorkspace.importDocument`, successful selection reset and early return; catch records error text, does **not** remove or rewrite key.
- `web/app.mjs:789-792`: rejected/missing recovery creates fresh 3×3 `Release Review` in memory, renders and reports status; no persistence call.
- `web/app.mjs:796`: top-level await bootstrap.
- `web/core.mjs:197-205`: schema, grid, audit hash/chain, replay and state validation.
- `web/core.mjs:105-113,148-163`: exact record shape, predecessor and hash verification.
- `web/core.mjs:181-195,220-233,264-270`: new-grid audit, revision editing, verified serialization.

## Deterministic test matrix

| # | Case | Expected / observed |
|---|---|---|
| 1 | Key absent | New revision-0 grid, no write, second start new grid |
| 2 | Valid saved grid | Restore revision 1, chain tip and selected index 0, no write |
| 3 | Malformed JSON | Rejected, old bytes untouched |
| 4 | JSON primitive `null` | Rejected, old bytes untouched |
| 5 | Unsupported schema | Rejected, old bytes untouched |
| 6 | Chain tip mismatch | Rejected, old bytes untouched |
| 7 | Tampered record hash | Rejected, old bytes untouched |
| 8 | Tampered predecessor | Rejected, old bytes untouched |
| 9 | Grid revision diverges from replay | Rejected, old bytes untouched |
| 10 | Cell content diverges from replay | Rejected, old bytes untouched |
| 11 | Missing provenance | Rejected, old bytes untouched |
| 12 | Extra audit field | Rejected, old bytes untouched |

For each rejection (cases 3–12), the harness also asserts: new revision-0 grid and one create record, error status, zero `setItem` calls, exact retained storage bytes, repeated rejection on a second startup, then successful persistence to a valid fresh document and verified restoration on a third startup. Storage fake and bootstrap extraction are local; no browser, network, npm, hardware, production source writes, or pushes.

## Test invocation

```sh
node --test tests/07-history-recovery-b-corrupt-bootstrap.mjs
```

Result: `tests 12; pass 12; fail 0` (Node host-runtime).

## Limits and follow-up boundaries

This does **not** prove browser DOM/rendering integration, unavailable localStorage property-getter behavior, legacy web-v1 migration under unusual history, or nonstandard storage accessors. It does not test `analysisReport`/report sink and must not be interpreted as such. Sibling OCP scope already covers write failures and import commit atomicity. Candidate source hashes are equal; equivalence is based on exact source bytes rather than independently rerunning tests in another worktree.

Three separate follow-up prompts target (1) storage read exception boundary, (2) legacy schema migration, and (3) hostile but syntactically valid provenance shape. No production edits are authorized.
