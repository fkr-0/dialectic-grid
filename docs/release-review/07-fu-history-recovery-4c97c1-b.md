# DG07 history recovery / revision — host-only review B

- OCP: `DIALECTIC-GRID-RECOVERY-REVISION-20261121-4835AC`
- Parent: `DIALECTIC-GRID-07-FU-REPORT-HISTORY-IDENTITY-INVALIDATE-PROMPT-20261121-4C97C1`
- Baseline: `25b4265de3afcd0847f22a4fe389b73e6662857a`
- Candidate: `7f07e440acdb1cd5dc9b975ec1f69b23424e27e5`
- Scope: host-only; no browser, hardware, npm, network, deployment, source edits.
- Comparison: `git diff 25b4265 7f07e44 -- web/app.mjs web/core.mjs` is empty; the relevant implementation is identical at both pins.
- SHA256: `web/app.mjs` = `f6589b733e18a1b4907f09e442f03dbff37cafd0f708af7cead8ccb536995dc4`; `web/core.mjs` = `aed52097088807db32a573003df0bc26e057a8caef068c64059b5efbe567d313`.
- Deterministic oracle: `node --test tests/07-history-recovery-revision-b.mjs` => **12 passed, 0 failed** (Node host only). Scenarios 01–10 exercise GridWorkspace core and assignment/storage models; 11–12 assert app source structure, **not browser UI execution**.

## Identity boundaries

1. Successful edit: `web/core.mjs:223–236` appends audit record, updates in-memory grid and revision. `web/app.mjs:628–655` invalidates analysis then persists; persist failure is advisory and does not undo the accepted edit (`web/app.mjs:484–503`). Tests 02–03.
2. Valid persisted recovery: `web/app.mjs:773–785` reads JSON and imports a replay-verified document; `web/core.mjs:197–205` verifies schema, chainTip and replay. Revision and provenance identity match stored data, not a new grid. Tests 04, 09.
3. Corrupt JSON or document: bootstrap catches failure and creates a **new in-memory revision-0 grid**; it does not clear or replace the corrupt stored entry (`web/app.mjs:776–791`). Tests 05–06 are model tests; full DOM/localStorage failure injection remains a follow-up.
4. Failed import: `workspace = await GridWorkspace.importDocument(document)` occurs after parsing; rejected import does not assign a new workspace; existing revision and chainTip persist (`web/app.mjs:710–729`). Test 07.
5. Valid file import: assigns a new GridWorkspace instance with imported revision/provenance, resets selectedIndex, invalidates analysis, and attempts local recovery persistence (`web/app.mjs:718–726`). Test 08.
6. Fresh bootstrap with absent storage: new revision-0 grid plus one creation provenance record, but bootstrap does not call persistWorkspace (`web/app.mjs:787–791`; `web/core.mjs:180–194`). Test 01.
7. No-op edit: no increment, no new audit record, no `invalidateAnalysis` or persistence in single-user save branch (`web/core.mjs:218–227`; `web/app.mjs:641–655`). Test 10.
8. **Report sink is not storage:** `analysisReport` is an ephemeral separate variable, invalidated on accepted edit/import/resize/create, while storage serializes `workspace.exportJson()` only (`web/app.mjs:435–486`). Test 11. A localStorage copy cannot reconstitute analysisReport by itself.

## Risk / exact epistemic boundary

- **Confirmed source behavior:** a successful edit whose setItem fails leaves revised memory but old/missing storage. After reload this can recover an **older valid grid**, or freshly bootstrap if none/corrupt; no automatic merge or report restoration. `Local recovery unavailable` status warns of this.
- **Confirmed source behavior:** corrupt stored copy remains untouched, so repeated startups can repeat fallback. A later successful edit/import/create can overwrite that entry; no automatic backup is created.
- **Not demonstrated:** actual browser event scheduling, quota exception behavior in an engine, cross-tab overwrite races, crash/power-loss durability, or persisted recovery during async races. Never conflate the grid chain/revision with report sink lifetime.
- **No candidate fix:** baseline and candidate app/core source are byte-identical, and the task is review-only.

## Independent follow-ups

See `agent-prompts/dg07-history-recovery-b-{storage-failure,corrupt-bootstrap,import-race}.md`. Each owns an isolated host-only fake-DOM or deterministic integration seam and must not edit production source; avoid duplicate report-sink async race tasks already running.
