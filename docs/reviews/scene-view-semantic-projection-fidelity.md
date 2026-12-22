# Scene View v1 — semantic projection fidelity (HOST-only static audit)

- OCP: `DIALECTIC-GRID-DG-SCENE-ADAPTER-SEMANTIC-PROJECTION-FIDELITY-20-20261120-99A020`
- Follow-up: `DG-SV-ADAPTER-FU-C-20261120-198CA1`; parent `DIALECTIC-GRID-DG-SV-FU-ADAPTER-SEAM-20261120-792945-C-20261120-198CA1`
- Source baseline: `25b4265de3afcd0847f22a4fe389b73e6662857a`; branch candidate `agent/dg-scene-view-oracle-20261120`.
- Method: declaration/source-text inspection only. The table below is a **proposed acceptance oracle**, **not 12 passing runtime tests**. No browser, DOM, assistive-technology, GPU, npm, network, device, source or Git mutation was performed.

## Evidence ledger and falsification of the prior hypothesis

The earlier review `docs/reviews/scene-view-adapter-seam-followup.md:54-60` asks for a semantic mirror, stable focus, live announcements, coalescing and preferences. It correctly labels those obligations as proposals, not implemented or tested behavior (`:80,84-90`).

- `/home/user/code/arcade-runtime/src/ui.d.ts:1-30` reexports canvas drawing, focus, safe-area, preferences and notice helpers; `:32-47` only reexports UI types. The exact declarations live in `src/index.d.ts`.
- Focus: `index.d.ts:2794-2803` declares `FocusItem {id,disabled?,hidden?,onActivate?}` and `createFocusNavigator.setItems/current/focus/move/activate/snapshot`. Grid focus at `:953-990` additionally exposes `isAvailable` for the index resolver, columns, direction and preferred column. **Neither interface has a viewport-clipped flag, DOM element, tabindex, focus() on an HTMLElement, keyboard event subscription, screen-reader event or documented fallback policy.** Hidden/disabled are representable; their actual exclusion/order semantics cannot be established from declarations alone. The adapter must prefilter clipped items and explicitly synchronize DOM focus after a projection swap.
- Visual clipping: `index.d.ts:2793` declares safe-area layout, `:2910-2940` declares fitted/wrapped Canvas text with `truncated`, `:2966-2994` command Canvas text with `truncated`; none supplies complete semantic status. Candidate `docs/architecture/scene-view-v1-contract.md:18-28` (via `git show agent/dg-scene-view-oracle-20261120:...`) defines 144×20 global tiles, 48-wide viewport, global player/hazards/encounters and independent render tick. Candidate `:42-44` requires a semantic DOM/text mirror but does not implement one.
- Notice: `index.d.ts:2996-3037` exposes `ArcadeNoticeInput.dedupe?`, `key`, `priority`, `duration`, a capacity-limited queue, `push/current/step/dismiss/clear/snapshot`; `:3039-3060` exposes Canvas drawing. **Neither key equality nor dedupe replacement/ordering/coalescing or ARIA live announcement behavior is declared.** `step(delta)` is queue progression, not a scene render tick. A separately controlled live region is obligatory, with event-level dedupe after coherent scene installation.
- Preferences: `index.d.ts:2810-2815` declares `reducedMotion`, `highContrast`, `captions`, `screenReader`, `textScale`, `set/snapshot/motion`. A generic `Record<string,unknown>` return does not prove validation, OS-preference sensing, storage, CSS propagation, reflow, ARIA or subscriber teardown. `src/ui.d.ts:5,7` exports preferences/theme helpers; Canvas theme/draw calls at `index.d.ts:2759-2769` are not automatic semantic preference propagation.
- `/home/user/code/arcade-runtime/src/sprites.d.ts:47-67` exports Canvas sprite helpers and `:1-46` their types; no intrinsic semantic labels, DOM fallback or authoritative scene projection.
- Candidate `scene-view-v1-contract.md:30,34-36,40-44` mandates strict materials and transactionally coherent revisions; no shipped adapter or browser integration is claimed (`:3,53`). A11y mirror and Canvas must use the **same accepted version**, never separately stitched snapshots. World/rules revisions are observability, not authorization.

## 12-case proposed static oracle (all expected, none executed)

The test fixture model uses immutable snapshot A (`epoch=A, render_tick=12, world_revision=2, rules_revision=1`), global 144×20 grid, viewport width 48. A DOM/text mirror is an independent adapter obligation; sample phrases are illustrative, **not strings present in the codebase**.

| # | Static input / boundary | Expected semantic DOM/text oracle | Evidence / unresolved implementation |
|---|---|---|---|
| 1 | A, viewport x=0..47; player (47,5) | Region/heading identifies Cypher Yard and viewport; player at global (47,5), full status exists in text independent of Canvas | Candidate :18-25,43; `index.d.ts:2910-2940`; not implemented |
| 2 | A, viewport moves x=48..95 with player still (47,5) | Heading changes to Archive Annex; global player remains in state/status, but offscreen player is not offered as an in-viewport focus target | Candidate :19,22-25,43; `index.d.ts:2794-2803`; adapter prefilter required |
| 3 | Seam crossing x=95→96 | District label changes Archive Annex→Signal Vault once, retains global coordinates, no stale district label under cached Canvas | Candidate :19,22; `index.d.ts:2793`; not tested |
| 4 | Visible focus IDs `a,b,c`; `b.hidden=true`, `c.disabled=true` | DOM tab/roving focus order admits only visible enabled `a`; neither hidden nor disabled activated; stable ID `a` preserved | `index.d.ts:2794-2803,965-990`; declaration offers flags, not proven filtering |
| 5 | Focused `b` becomes clipped after viewport change | Focus moves deterministically to first visible enabled item `a` (or explicit noninteractive scene heading if none), never offscreen/removed DOM | Candidate :22,43; `index.d.ts:2795-2802`; policy to implement |
| 6 | 5×20 global hazard/status entries, Canvas `maxLines=2` truncates | Semantic status reports all relevant nondecorative fields and warning labels; truncation affects Canvas only, not accessible text | `index.d.ts:2921-2922,2977-2994`; candidate :24,43 |
| 7 | A/t12 → valid t13 status-only no world edit | DOM/status changes atomically at t13; no forced repetitive live announcement for render-only ticks; Canvas and mirror version t13 | Candidate :26-28,34-36,43; earlier review :66-69,77 |
| 8 | A/t12 → invalid t14 gap or mismatched before-material | Mirror retains entire accepted t12 state, announces one recoverable synchronization error; no partial t14 text or focus changes | Candidate :30,34-36; earlier review :68,70; no implementation |
| 9 | Three identical warning events before a paint | Persistent warning/status remains readable; bounded live announcement (at most one for equivalent `key` in the chosen coalescing window), not three speech bursts | `index.d.ts:2996-3037` defines `key/dedupe` but not ARIA/coalescing semantics |
| 10 | Warning A, distinct critical error B, then warning A | Critical B is not silently lost through dedupe; deterministic priority/order, semantic error text preserved; queue display policy and live speech policy independently specified | `index.d.ts:2996-3037`; neither priority ordering nor live policy proved |
| 11 | Toggle highContrast, reducedMotion, screenReader, textScale=1.5 | Snapshot-driven Canvas styling/motion and DOM CSS/text scale, readable labels and announcements update coherently; reduced motion does not halt scene data, screenReader never hides visual status | `index.d.ts:2810-2815,2759-2769`; candidate :43-44; no automatic wiring declared |
| 12 | Unmount g1 after pending notice/resize/focus callback; remount g2 | Old g1 cannot mutate DOM focus/live region, announce or paint; g2 mirrors only newly accepted projection; Canvas failure still leaves full semantic status | Candidate :43-44; earlier review :60,73-75; generation fencing proposed, not tested |

## Reproducible HOST-only observations

Commands (read-only, individually executable in the `dialectic-grid` workspace; no cargo/npm/browser required):

```sh
git rev-parse HEAD
git status --short
nl -ba docs/reviews/scene-view-adapter-seam-followup.md
git show agent/dg-scene-view-oracle-20261120:docs/architecture/scene-view-v1-contract.md | nl -ba
nl -ba /home/user/code/arcade-runtime/src/ui.d.ts
nl -ba /home/user/code/arcade-runtime/src/sprites.d.ts
nl -ba /home/user/code/arcade-runtime/src/index.d.ts | sed -n '953,990p;2793,2815p;2910,2940p;2966,3060p'
```

Observed: HEAD `25b4265de3afcd0847f22a4fe389b73e6662857a`; `git status --short` showed pre-existing untracked `agent-prompts/`, `bridge.yml`, `docs/release-review/`, `docs/reviews/`, `prompts/`. Exact `ui.d.ts` exports at lines 5-9,20,24-29 and notice declarations in `index.d.ts:2996-3037` confirmed; the candidate explicitly says proposed, not production (`:3,53`). Static inspection does **not** measure actual focus navigation, ARIA speech, DOM update ordering, queue dedupe algorithm or browser accessibility support.

## Residual verification lanes (independent, read-only)

1. **Focus/viewport static seam audit:** build exhaustive table for x=47/48/95/96, hidden/disabled, initialId removal, no available item, keyboard/programmatic focus; deliver own report without source mutation.
2. **Notice/live-region policy review:** distinguish `dedupe` and queue priority from speech coalescing; spell out critical-event non-loss and empty/live-region lifecycle oracle; deliver independent evidence report.
3. **Preference and teardown propagation review:** audit exact type limits, textScale invalid values, persisted preference non-guarantees, generation races and Canvas failure fallback; produce independent static test plan.

The three lanes are proposals for OCP follow-up dispatch and must not be confused with completed runtime tests. No source modifications, Git mutations, browser or devices are authorized.
