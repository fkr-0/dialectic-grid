# DG07 recovery B: storage write failure and reload provenance

Task: `DIALECTIC-GRID-DG07-HISTORY-RECOVERY-B-STORAGE-FAILURE-20261121-14F220`  
Scope: host-only, no production source edit, no in-flight analysis sink races.

## Pinned source

- Baseline: `25b4265de3afcd0847f22a4fe389b73e6662857a`
- Candidate: `7f07e440acdb1cd5dc9b975ec1f69b23424e27e5`
- `git diff 25b4265 7f07e44 -- web/app.mjs web/core.mjs`: empty.

## Finding

An accepted edit is committed to the in-memory grid and audit trail **before**
the best-effort localStorage persistence. A storage quota failure returns
`false` from the persistence function and produces a warning, but does not
roll back the edit, its incremented revision or its chain tip. On reload,
bootstrap reads the *last successfully stored document*; where storage is
absent or inaccessible, it creates a fresh grid. Therefore a displayed
revision/chainTip is not a durability acknowledgment.

The report sink (`analysisReport`) is independent of both the live grid and
the stored recovery document. Its invalidation is executed on changed edits
before persistence; these tests exclude async provider completions and do not
assert any stale-sink race outcome.

## Source anchors (both pinned revisions)

| Source | Lines | Significance |
|---|---:|---|
| `web/core.mjs` | 220–233 | No-op returns false; successful edit appends audit, mutates cell, increments revision |
| `web/core.mjs` | 120–145, 216–218 | Chain tip derives from latest hashed audit record |
| `web/core.mjs` | 197–205 | Imported document checks chain tip and exact replay |
| `web/core.mjs` | 264–270 | Export verifies memory provenance and serializes document |
| `web/app.mjs` | 484–499 | `setItem` failure caught; recovery warning only |
| `web/app.mjs` | 599–624 | New grid replaces memory before attempted persistence |
| `web/app.mjs` | 628–656 | Changed edit invalidates analysis, then tries persistence; no-op skips it |
| `web/app.mjs` | 769–792 | Bootstrap loads stored document or creates fresh default |

## Deterministic evidence

`node --test tests/07-history-recovery-b-storage-failure.mjs`

16 tests, 16 passed, 0 failed (eight scenarios against each SHA):

1. Static app save/load ordering and error contract.
2. Missing storage creates a fresh grid.
3. Quota error after accepted edit preserves live revision/tip but not disk.
4. Older valid stored document remains authoritative on reload.
5. Throwing storage getter results in bootstrap fallback.
6. New grid plus quota error retains old stored grid.
7. No-op preserves revision, tip and audit length.
8. Successful persistence restores matching grid, revision and tip.

The test loads exact `web/core.mjs` bytes through `git show` and exercises
real `GridWorkspace` methods. It additionally checks source control flow
in exact `web/app.mjs` bytes. Persistence and reload are modeled with an
in-memory Storage stub matching those source paths; **this is not a DOM/browser
E2E run**, nor proof about crash-level atomicity of a real browser's storage.

## Consequence and boundaries

The warning suggests exporting a portable copy, but in-memory updates remain
available until the page is lost. A later successful save would persist the
then-current memory. This is best-effort local recovery, not transactional
durability. The test makes no claim about malicious storage getters, cross-tab
storage races, browser eviction, or a concurrent analysis provider response.

## Follow-up seams

- Browser DOM E2E confirmation of the exact status text and reload behavior.
- Cross-tab interleaving and storage-event provenance (separate from async
  analysis sink races).
- Explicit durability acknowledgment semantics / export warning UX review.
