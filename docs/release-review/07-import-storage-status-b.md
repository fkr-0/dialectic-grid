# DG07 import/storage status — independent host verification

- Parent: `DIALECTIC-GRID-DG07-HISTORY-RECOVERY-B-IMPORT-RACE-20261121-2F6979`
- Worker: `DIALECTIC-GRID-DG07-IMPORT-STORAGE-STATUS-20261121-B-20261121-B61B4D`
- Pinned revisions: `25b4265de3afcd0847f22a4fe389b73e6662857a`, `7f07e440acdb1cd5dc9b975ec1f69b23424e27e5`
- `web/app.mjs` SHA256 at **both** revisions: `f6589b733e18a1b4907f09e442f03dbff37cafd0f708af7cead8ccb536995dc4`
- Command: `node tests/07-import-storage-status-b.mjs` — **20/20 passed** (ten source-coupled cases per revision)

## Source proof and observed behavior

| Source lines (`web/app.mjs`, both pins) | Observation |
| --- | --- |
| 484–490 | `persistWorkspace` catches `exportJson()` and `localStorage.setItem()` failures, resolving `false` rather than rejecting. |
| 493–499 | `persistAndStatus` shows an `info` warning when persistence returns `false`; the positive prefix still asserts provenance verification. |
| 711–724 | `importGrid` assigns `workspace` at 719, changes selection/UI at 720–723, then awaits persistence at 724. No rollback follows. |
| 725–729 | The broad catch labels *any* later rejection `Import rejected`, including synthetic `persistAndStatus` rejection after memory acceptance. `finally` resets input. |
| 775–791 | Bootstrap reads storage rather than the volatile workspace, verifying stored data or creating a fresh grid if recovery fails. |

The test harness extracts and executes the actual `persistWorkspace`, `persistAndStatus`, and `importGrid` bodies from each `git show` revision in `node:vm`, replacing only core import, DOM, and storage interfaces. It directly observes memory revision, stored bytes, status kind/message, selection reset, and operation order. Tests include ordinary success, quota throw, security throw, serialization rejection, unexpected status rejection, status UI throw, malformed JSON, provenance rejection, multiplayer gate, and input cleanup. The baseline copies of `web/app.mjs` are byte-identical on both tested revisions.

## Truthfulness and reload provenance

For a quota or security exception, the import is **accepted in memory**; `persistWorkspace` returns false and `persistAndStatus` correctly warns that local recovery is unavailable. If an older JSON revision remains in storage, a subsequent reload reimports that older revision (source inference from lines 777–783, with stored-byte behavior observed in the harness). This is not a successful durable import. A synthetic rejection from `persistAndStatus` is captured by the import catch and produces a false `Import rejected` message after a successful in-memory commit. A synchronous status UI throw is also caught and can leave a new persisted revision alongside an error message, although a second throw from the catch status propagates; the harness asserts this distinction.

## Evidence limitations

- No browser, real DOM, real `Storage` implementation, GPU, npm, network, or devices used.
- The simulated imported workspace is deliberately minimal; this verifies **control flow**, not actual `GridWorkspace.importDocument` replay correctness. A rejection is explicitly injected at that interface.
- Reload is a static source inference corroborated by stored bytes, not an end-to-end browser refresh test.
- Artificially overriding `persistAndStatus` demonstrates an *unexpected rejection seam*, not a proven naturally occurring path during the ordinary `setItem` throw, which resolves `false`.
- No production edits and no `next.md`.

## Follow-up ownership

1. Independently validate bootstrap storage read failures, corrupted old revisions, and what is left untouched.
2. Independently falsify UI-status throw and rollback/message separation with host DOM fakes.
3. Independently validate storage serialization and multi-import ordering without entering analysis/report-sink ownership.
