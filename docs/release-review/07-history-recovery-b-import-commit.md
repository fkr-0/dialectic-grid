# DG07 history recovery B — import commit

OCP: `DIALECTIC-GRID-DG07-HISTORY-RECOVERY-B-IMPORT-RACE-20261121-2F6979`.

## Provenance and method

- Baseline: `25b4265de3afcd0847f22a4fe389b73e6662857a`.
- Candidate: `7f07e440acdb1cd5dc9b975ec1f69b23424e27e5`.
- `git diff 25b4265 7f07e44 -- web/app.mjs web/core.mjs` was empty.
- `web/app.mjs` SHA256: `f6589b733e18a1b4907f09e442f03dbff37cafd0f708af7cead8ccb536995dc4`.
- `web/core.mjs` SHA256: `aed52097088807db32a573003df0bc26e057a8caef068c64059b5efbe567d313`.
- Extracted `importGrid` function SHA256: `6ef9d609865cb02cb095b38a6c2dc46fdf9c64c5e59fc5164b7618dcfd25c9fe`.
- Runtime: Node VM executes the exact extracted `importGrid` source, real `GridWorkspace` provenance code, fake file.text promises and mocked UI/persistence collaborators. This is **not** browser E2E and does not execute app bootstrap or DOM wiring.

## Source-grounded commit ordering

- `web/app.mjs:710-729`: multiplayer gate precedes file read; `JSON.parse(await file.text())` precedes awaited `GridWorkspace.importDocument`; only after both pass does `workspace = ...` commit; then `selectedIndex = 0`, setup sync, render, analysis invalidation, and persistence/status. `finally` clears the file input.
- `web/core.mjs:197-205`: schema, grid, audit records, chain tip, and replay equivalence are verified before returning a fresh instance. `web/core.mjs:217-242`: subsequent edit increments imported revision and extends audit chain.
- `web/app.mjs:484-497`: persistence catches localStorage failures and returns a boolean; the user-facing status can indicate unavailable recovery without reverting the in-memory import.

## Deterministic evidence

`node tests/07-history-recovery-b-import-commit.mjs` — **12 PASS**.

Cases: valid import identity/index reset; revision/tip retention; chain continuation; invalid JSON; invalid schema; tampered tip; rejected deferred text; delayed resolve; simulated persistence rejection; reported persistence unavailability; multiplayer gate; and inverted completion order of two imports.

## Findings

1. **Validation atomicity holds at the import commit boundary**: rejected parse/replay leaves the old instance and selection intact, with no persistence call in the harness.
2. **Persistence is not part of an atomic transaction**: storage failure does not roll back successful in-memory import. The real `persistWorkspace` swallows storage exceptions and reports a warning; a synthetic rejected `persistAndStatus` is caught by the generic `Import rejected` handler *after* commit and therefore can misleadingly say rejected.
3. **Import concurrency is last-completer-wins**: two overlapping file reads can apply in reverse user-invocation order. No import generation/epoch guard exists around the awaited file read/import validation. This is a reproducible race, not a claim that the UI necessarily lets users trigger it during ordinary file-input interaction.
4. **Revision identity**: a valid imported revision and chain tip survive import, and next edit derives revision +1 from that imported state. A rejected import retains previous identity.

## Bounds

Excluded: runAnalysis in-flight invalidation, report sinks, browser/DOM, GPU, network, devices. The harness tests extracted app source with mocked collaborators and real core, not integrated localStorage or a browser event queue. No application source changed. Three follow-up prompt scopes are independently bounded to stale-import prevention, real storage status semantics, and UI input-event reachability.
