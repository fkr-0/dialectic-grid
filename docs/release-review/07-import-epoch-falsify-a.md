# DG07 import epoch falsification A

- OCP: `DIALECTIC-GRID-DG07-IMPORT-EPOCH-FALSIFY-20261121-A-20261121-25A602`
- Baseline: `25b4265de3afcd0847f22a4fe389b73e6662857a`
- Candidate: `7f07e440acdb1cd5dc9b975ec1f69b23424e27e5`
- Test: `node --test tests/07-import-epoch-falsify-a.mjs`: **16 pass / 0 fail**, eight deterministic test cases repeated per commit.
- Test SHA256: `59944b63497fdf356280851eca24b85dab8af92d4d1be9439551eea38697d3c0`.

## Exact source

At both revisions, `web/app.mjs:711-730` implements `importGrid`. The first asynchronous boundary is `file.text()` (line 718), the second is `GridWorkspace.importDocument(document)` (line 719). Assignment to the global workspace is made at line 719 with no request sequence/epoch check and no state revision comparison. The selected cell resets at line 720; render and analysis invalidation occur at lines 721-723; persistence follows at line 724. A rejection only sets the error status (725-726). The file input is unconditionally reset in 727-729. `web/app.mjs:747-750` (change listener) starts `importGrid(file)` without awaiting or serializing previous calls. `web/app.mjs:615-640` contains the separate edit pathway, whose effect is not protected against an outstanding import.

## Runtime evidence

The test harness reads each pinned `web/app.mjs` directly using `git show`, extracts and evaluates the actual function body in Node VM, and controls File.text promise resolution, validation fulfillment, state writes, selected index, and UI callbacks.

1. Later-invoked import resolves first; earlier-invoked import resolves last and **wins**, contrary to last-intent ordering.
2. Reverse resolution yields expected newer final state; demonstrates order dependence.
3. User changes in-memory workspace while `file.text()` is pending; import replaces it.
4. Older malformed file rejection leaves newer state intact while overwriting status.
5. Earlier read resolved first, but its validation resolves last; it still wins.
6. A user edit after newer import but before older import is discarded.
7. Late import resets selected cell and emits another analysis invalidation; these are consequences, not the cause.
8. Rejected `file.text()` leaves the original workspace unchanged.

Each case repeats independently on both SHAs (16 assertions/scenarios; 16/16 passing). No production fix, browser, GPU, npm, external network, physical device, or CI was used.

## Interpretation / boundaries

**Confirmed:** the import handler has no stale-import commit guard, and the source-extracted handler demonstrably overwrites newer state in adversarial deterministic schedules.

**Not claimed:** full DOM/browser dispatch, storage quota behavior, actual cryptographic replay timing, external multiplayer behavior, or a production mitigation. The `GridWorkspace.importDocument` collaborator is stubbed; the test verifies UI-handler settlement semantics and not cryptographic provenance validity. No `runAnalysis()` in-flight invalidation or analysis report sink claims are made.

## Remediation guidance (not implemented)

Track an import generation and state modification generation. Capture both on invocation; after every await, commit only if the import intent remains current and the state has not changed. Decide explicitly whether a later invalid file should invalidate an earlier still-pending valid import; this is a product semantics choice. Add DOM-level and real-core conformance tests before production changes.
