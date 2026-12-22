# Scene View v1 — epoch continuity and semantic UI seam (HOST-only review)

- OCP: `DIALECTIC-GRID-20261120-DG-SV-SCENE-EPOCH-SEMANTIC-REVIEW-20261120-57EE93`
- Unique scope: `DG-SV-ARCADE-SCENE-SEMANTIC-20261120-C`
- Baseline HEAD observed: `25b4265de3afcd0847f22a4fe389b73e6662857a`
- Reviewed candidate: `agent/dg-scene-view-oracle-20261120:docs/architecture/scene-view-v1-contract.md` (proposed only).
- Boundary: static declarations/source and review documents; no browser, GPU, Node/npm execution, network Git, implementation or product runtime test.

## Verdict and provenance

**Not yet a complete adapter contract.** Candidate contract lines 3–9 distinguish independent presentation `render_tick` from world/rules/exploration; lines 13–30 define global 144×20, 48-wide viewport and bounded immutable scene; lines 32–36 specify a base tick and an increasing next tick but only `next > base`, while simultaneously requiring gap resync. This is logically insufficient: `base=12,next=14` passes the numerical inequality but must be rejected as a gap. Require **exact +1 within a producer epoch** or explicitly versioned cumulative/coalesced semantics with unambiguous before-state proof. No coalescing contract was observed.

The candidate has no producer-incarnation `epoch` field (candidate lines 13–36), and no mount `generation`. Both are **proposed adapter/producer additions**, not Arcade APIs. The proposed seam in `docs/reviews/scene-view-adapter-seam-followup.md:18-50` adds those fences; its rows at :62–80 are test plans, not executed checks. `docs/reviews/scene-view-arcade-resource-lifecycle.md:18-50,62-80` likewise proposes renderer lifecycle and a fake-scheduler acceptance plan, not a deployed adapter.

Actual Arcade declarations: `/home/user/code/arcade-runtime/src/sprites.d.ts:1-67` merely reexports sprite/Canvas primitives; `src/index.d.ts:473-501` consumes a preexisting `CanvasImageSource` and Canvas2D/OffscreenCanvas2D context. `src/index.js:1296-1302,1311-1369` validates and synchronously draws, with `restore()` in finally, without projection ingestion, frame scheduling or lifecycle ownership. `src/ui.d.ts:1-47` reexports Canvas UI/focus/preferences/notices; `src/index.d.ts:2793-2815,2996-3042` offers focus and notice queue operations, not DOM focus, ARIA live-region or automatic teardown. `src/index.js:10741-10820` provides queue dedupe and notice-duration stepping, not scene ticks or accessible announcement policy. The review's proposed DOM mirror remains consumer-owned. These are **declared/observed boundaries**, not claims about uninspected application wiring.

## Proposed deterministic acceptance rule

Use canonical unsigned decimal strings for u64 ticks/revisions (no JS Number conversion); validate syntax/range before arithmetic. Snapshot must be one coherent authority read, checked completely, then installed as a single immutable `{epoch,renderTick,worldRevision,rulesRevision,tiles,overlays,player,viewport,semanticStatus}`. Preserve the global row-major 2880 cells: `index=y*144+x`; viewport clip does not reindex. Reject unknown materials rather than silently showing concrete (candidate lines 13–30,38–44).

1. **Generation and epoch:** every mount/replacement increments an opaque local generation; each producer incarnation supplies a distinct epoch. A new epoch is accepted only through a complete snapshot, never through a delta. Re-subscribe, restore, suspend/resume with uncertain continuity, or switch producer: fence stale callbacks; retain old coherent projection until an atomic valid new snapshot arrives, and mark stale view as such.
2. **Delta validation:** require matching schema and epoch, exact base triple, and `next.renderTick=base.renderTick+1` with checked overflow. Require nondecreasing world/rules revisions; world +1 iff valid nonempty sorted unique before-checked cell edits; no edits iff unchanged. A rules revision increase needs complete rules-dependent semantic projection, otherwise resync. Disallow rewind, gap, duplicate/replay, unknown ID, invalid cell index and incoherent viewport.
3. **Transactional install:** validate *all* changes and overlay/status fields against the same prior immutable projection before staging the full replacement. On failure retain entire old version (Canvas and semantic mirror), enter resync-pending exactly once per epoch/generation until resolved, and ignore ordinary deltas while pending. No partially updated tiles, focus or HUD.
4. **Callbacks:** capture generation and epoch on RAF, decode completion, subscriptions, observers and announcements; check them on delivery even if canceled. Dispose fences first, then abort/unsubscribe/cancel/detach/release owned resources exactly once. A graphics failure cannot change authority or remove accessible status.
5. **Semantic mirror:** derive independent DOM/text representation from *the same installed version* as Canvas: scene/district/title, global viewport, player, hazard/encounter descriptions, status and permissible command labels. Canvas is decorative, not an accessibility tree. Stable focus IDs and deterministic reading/tab order (scene heading → status → alerts → actions → optional detail); filter hidden, clipped and disabled controls; preserve existing focus iff still eligible, otherwise deterministic nearest eligible successor then preceding item then heading. Do not force focus on every presentation tick. Queue meaningful changes/errors in a bounded accessible live region, coalesce by semantic key independently of render tick, never emit one announcement per cosmetic frame. Preference high contrast, reduced motion, screenReader and textScale must influence both views. `createFocusNavigator` is only a focus *model* (`src/index.d.ts:2793-2815`), `createArcadeNoticeQueue.step` is notice expiry (`src/index.d.ts:3020-3037`; `src/index.js:10812-10820`).
6. **Authority:** no renderer, hitbox, DOM action, sprite collision heuristic, semantic preference or revision number writes world, game, governance or federation state. Action intent traverses existing authoritative validation; projection is observable data only (candidate lines 3–9,32–44).

## Pure fake-projection table — **proposed, not executed**

All cases use immutable A epoch `eA` snapshot t12/w2/r1 with 2880 valid tiles, and a recorded sink `(install,paint,semantic,announce,focus,requestSnapshot,authorityCall)`. Invoke callbacks synchronously with a fake queue; no browser is needed.

| Case | Input/event | Required oracle |
|---|---|---|
| S1 happy sequential | A12 → delta base (12,2,1), next (13,3,1), one sorted before-valid cell | One atomic install at t13; Canvas and semantics share t13; zero authority calls |
| S2 no-op presentational | A12 → (13,2,1), zero cell changes | Install t13, no world mutation; no forced focus/announcement for cosmetic tick |
| S3 strict gap | A12 → (14,2,1) | Reject, A12 intact, one resync, zero partial sinks |
| S4 duplicate/reordered | A12 → valid t13 → repeat t13 and late t12 | No replay, duplicate announcements, focus churn or authority calls; stale policy explicitly classified |
| S5 malformed transaction | A12 → t13 with duplicate (x,y), wrong `before`, unknown material or invalid viewport | Each independently rejects all changes, keeps A12, one resync; never partially paints |
| S6 rules incompleteness | A12/r1 → t13/r2 with incomplete rules/status projection | Reject and resync; old semantic actionable labels remain consistent and marked stale |
| S7 tick overflow | A at MAX_U64 → delta next 0 or MAX+1 | Reject rather than wrap or lose precision |
| S8 epoch rollover | eA/MAX snapshot → eB/t0 full snapshot → delayed eA delta | Atomic eB install, eA callback ignored; no tick-based cross-epoch comparison |
| S9 generation teardown | g1 A12 with pending RAF/decode/notice → dispose → g2 eB snapshot → fire g1 callbacks despite cancellation | Zero writes by g1 after fence; one owned cleanup; g2 unaffected |
| S10 subscription replacement | g1 subscription S1 → new subscription S2 within same app, late S1 event | Old subscription identity fenced even if epoch string collides; only current callback effective |
| S11 semantic geometry seam | viewport x47→48, x95→96; hidden/clipped action; missing image | Correct global 48-column boundaries, clipped action omitted from focus, stable textual fallback |
| S12 focus/live policy | active ID survives then disappears, ten cosmetic ticks, two same-key hazard alerts | Preserve valid ID; deterministic eligible fallback when removed; bounded coalesced alert; no cosmetic spam |
| S13 graphics negative | Canvas draw throws; semantic status already committed | Canvas failure reported; projection and semantic mirror still coherent, zero gameplay authority calls |
| S14 suspension/restore | A12 → hidden skips t13 → t14; restore | No application of t14 to t12; one coherent snapshot request before visual resumption |

Negative controls: deliberately test a faulty comparator `next>base` (S3 must fail it), JS Number conversions at 2^53, `renderTick` as exploration tick, same-epoch assumption across producer restart, subscription cancellation without fence, Canvas-only labels, notice queue dedupe equated with ARIA, and sprite hitbox directly editing a tile. They must be rejected by the oracle. Tests have **not** been written or run.

## Reproducible HOST-only commands and observed output

Via authenticated projmgrauth workspace command:

- `git status --short --branch` → `## main...origin/main [ahead 4]`; preexisting untracked `agent-prompts/`, `bridge.yml`, `docs/release-review/`, `docs/reviews/`, `prompts/`.
- `git rev-parse HEAD` → `25b4265de3afcd0847f22a4fe389b73e6662857a`.
- `git show agent/dg-scene-view-oracle-20261120:docs/architecture/scene-view-v1-contract.md` → candidate header states proposed fixture/oracle, no shipped Rust export; gap language and loose inequality both present.
- `nl -ba /home/user/code/arcade-runtime/src/sprites.d.ts` → exports/reexports at 1–67; `nl -ba .../ui.d.ts` → UI exports 1–47.
- `sed -n '965,995p;2790,2820p;2990,3045p;470,515p' /home/user/code/arcade-runtime/src/index.d.ts` → sync Canvas signature, focus/preferences/notice declarations.
- `sed -n '1290,1375p;10735,10825p' /home/user/code/arcade-runtime/src/index.js` → sync draw/finally restore, notice dedupe and expiry.
- No runtime, browser, GPU, npm or network verification was attempted. This inspection does not prove negative API absence outside the inspected entrypoints.

## Three distinct bounded follow-up OCP briefs

These are **dispatch-ready prompt specifications**, not delivered agents or executed tests. Each must inherit the user's full mandatory recursive delegation contract, verbatim, and the HOST-only restrictions.

### C1 — Strict sequence and numeric boundary oracle

Unique `DG-SV-SEM-FU-SEQ-20261120-C1`. Own `docs/reviews/scene-view-sem-sequence-oracle.md` only. Inspect candidate contract and test fixture oracle read-only, build a pure deterministic host-side fixture test matrix for t12→13, gap 12→14, duplicate, reordered, MAX_U64, 2^53 precision, world/rules revision cross-products and incomplete rules projection. No source edits or browser. Acceptance: exact file:line, reproducible static/test commands with observed results, authoritative vs proposed distinction, SHA/diff and checkpoint; no implementation claims. Report discrepancies to parent.

### C2 — Epoch/generation replacement race oracle

Unique `DG-SV-SEM-FU-EPOCH-20261120-C2`. Own `docs/reviews/scene-view-sem-epoch-races.md` only. Independently falsify identity across new snapshots, subscription replacement, resync in flight, synchronous callback during unsubscribe, late RAF/image completion after dispose, restore and repeated disposal. Use pure fake-callback event tables, no browser/GPU/npm/source edits. Acceptance: per-case exact event ordering and counter oracle, citations to Arcade declarations/JS, tests explicitly labeled proposed versus executed, SHA/diff, checkpoint and followup.

### C3 — Semantic accessibility/authority sink oracle

Unique `DG-SV-SEM-FU-A11Y-20261120-C3`. Own `docs/reviews/scene-view-sem-accessibility-authority.md` only. Review Arcade focus/preferences/notice declarations and candidate read-only view; specify deterministic text mirror schema, focus fallback and order at district clipping boundaries, bounded live alert coalescing, texture failure and forbidden direct edits. Provide pure fake projection case matrix and negative controls independent of Canvas. No DOM/browser claims or source changes. Acceptance: precise file:line, observed static commands, proposed test expectations clearly separated, authority-call spy always zero, SHA/diff and checkpoint.

The full recursive contract must accompany each prompt, not merely this brief. No receipt may be reported as verification of a child's work.
