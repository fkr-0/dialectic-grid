# Scene View v1 — Arcade Runtime adapter seam follow-up

OCP: `DIALECTIC-GRID-DG-SV-FU-ADAPTER-SEAM-20261120-792945-C-20261120-198CA1`  
Parent: `DIALECTIC-GRID-20261120-SCENE-VIEW-LIFECYCLE-TICKS-E63A20-20261120-792945`  
Scope: static HOST-only audit; original sources unchanged. The candidate is not a shipped Rust API or a demonstrated browser adapter.

## Source-grounded findings

| Boundary | Declared / established | Not demonstrated |
|---|---|---|
| Sprite entrypoint | `/home/user/code/arcade-runtime/src/sprites.d.ts:1-67` reexports frame geometry, manifest, clip, resolve and Canvas draw helpers; `src/index.d.ts:473-501` accepts 2D/Offscreen 2D context, `CanvasImageSource`, frame and draw options. | No authoritative tile store, scene snapshot/delta parser, render tick, epoch, abort, frame scheduling, context loss recovery or resource disposal contract. |
| UI entrypoint | `/home/user/code/arcade-runtime/src/ui.d.ts:1-47` exports focus, preferences, notices, safe-area, Canvas HUD helpers. `src/index.d.ts:971-990,2793-2815,2996-3042` gives focus item filtering, preference snapshot/motion, notice queue/Canvas display. | No guaranteed DOM/accessibility tree, live-region announcement, event subscription teardown, keyboard routing, notice coalescing semantics or persistent preference policy. |
| Scene candidate | `git show agent/dg-scene-view-oracle-20261120:docs/architecture/scene-view-v1-contract.md:3-9,13-30,42-44`: 144×20 global tiles; 48-wide viewport; local presentation tick independent of game time; read-only UI/sprite consumers. | No production export, serializer, transport, collision/authorization bridge or visual/runtime E2E. |
| Delta | Candidate contract `:34-36` says tick strictly increases and gaps resync; fixture `git show ...:tests/scene_view_contract.rs:214-259` requires exact base triple and `tick=base+1`, transactionally staged. | Coalesced transport delta semantics are contradictory; accepting arbitrary larger ticks is unsafe until amended. |

Do not infer runtime behavior merely from a TypeScript declaration: exposed methods do not prove cancellation, event ordering, DOM semantics or disposal. World and governance revisions are observability versions, never permits. Exploration tick is not render tick (candidate contract line 7).

## Minimal proposed adapter-local typing (review sketch, not a source patch)

```ts
type UInt64 = string; // canonical decimal, validated 0..2^64-1; no JS Number precision loss
type Epoch = string; // opaque unique producer incarnation
type RevisionVector = Readonly<{ renderTick: UInt64; worldRevision: UInt64; rulesRevision: UInt64 }>;
type SceneProjection = Readonly<{
  schema: 'scene-view-v1'; epoch: Epoch; version: RevisionVector;
  tiles: readonly number[]; // validated 2880 IDs, global row-major
  viewport: Readonly<{ x: number; y: number; width: number; height: number }>;
  // player, overlays, labels and HUD are immutable semantic projection fields
}>;
type Delta = Readonly<{
  epoch: Epoch; base: RevisionVector; next: RevisionVector;
  orderedCells: readonly Readonly<{ x: number; y: number; before: number; after: number }>[];
  rulesProjection?: unknown; // must be validated complete or force snapshot
}>;
type SceneAdapterPort = Readonly<{
  subscribe(onMessage: (message: SceneProjection | Delta, epoch: Epoch) => void,
            options: { signal: AbortSignal }): () => void;
  requestSnapshot(reason: 'initial' | 'gap' | 'mismatch' | 'restore' | 'replay',
                  options: { epoch: Epoch; signal: AbortSignal }): Promise<void>;
  // deliberately no command, edit, collision or authorization operation
}>;
type MountedSceneView = Readonly<{
  mountGeneration: number;
  apply(message: SceneProjection | Delta): 'installed' | 'ignored' | 'resync';
  suspend(): void; resume(): void;
  dispose(): void; // idempotent; fences pending callbacks before resource release
}>;
```

The epoch and generation are required locally even though absent from the current candidate schema. Every callback (RAF, subscription, image load, resize, context restore, accessibility update) captures a generation and abort signal; stale work must neither draw nor mutate installed projection. Snapshot install is atomic. Delta requires exact epoch and base triple, no overflow, `next.renderTick=base.renderTick+1`, nondecreasing rules revision and world +1 iff nonempty valid cell edits. A rules increment without complete rules-dependent projection forces resync. `dispose()` first fences generation, then aborts/unsubscribes, cancels RAF, detaches listeners/observers, disposes graphics/caches and disconnects semantic observers. `suspend()` pauses visual work but must not silently skip source deltas; otherwise `resume()` requests a coherent snapshot. Resizing alone should invalidate render-size derivations, not gameplay state. These are proposed invariants, not library guarantees.

**No authority escalation:** adapter consumption and canvas hitboxes never call world edit APIs. User intent must traverse existing game command, governance and federation validation. On invalid material or broken projection, retain previous coherent scene, emit noninteractive error text and resync; never substitute an unknown material as concrete.

## Semantic UI acceptance obligations

- The Canvas rendering path is decorative/presentation. Provide a separate semantically structured DOM or text-mode mirror with scene title, viewport/district context, player/hazard/encounter descriptions, actionable command list and full status (not only clipped HUD text); synchronize from the **same installed** immutable projection.
- Keep deterministic focus order and stable focus IDs; exclude clipped/hidden/disabled items, preserve focus where still valid, otherwise move to a predictable visible fallback. `createFocusNavigator` and `createGridFocusNavigator` only supply declared primitives, not DOM focus by themselves.
- Announce meaningful state changes and errors via an accessible live region with bounded coalescing; avoid announcing every presentation tick. `createArcadeNoticeQueue` does not prove ARIA delivery, and its `step(delta)` is a UI notice progression, not the producer render tick.
- Map high contrast, reduced motion, screen-reader and text scale preferences into both Canvas and semantic mirror. Avoid animation-driven game state; use stable labels when textures fail, and never let a graphics failure hide the semantic status.
- After context loss/unmount, no stale live-region update, focus mutation, notice delivery or Canvas paint from the former generation.

## Deterministic read-only interop acceptance matrix

| Input/event sequence | Expected port/adapter/UI result |
|---|---|
| mount g1, snapshot A/t12/w2/r1, draw | exactly one accepted scene; global 2880 cells retained, viewport clipped only visually; semantic mirror same version |
| A/t12 → delta A base 12→13 w2→3 with sorted before-checked changes | one atomic install; sprites and semantic mirror use version 13, never mixed |
| A/t12 → delta 12→14 → later 12→13 | first gap causes one snapshot request; old/later delta ignored while awaiting; prior projection unchanged |
| A/t12 → duplicate delta 12→13 after acceptance | no duplicate application, animation event, UI notice or authority call; explicit duplicate/error policy needed |
| A/t12 → delta with wrong before, duplicate coordinates, unknown ID, stale rules base | reject entire transaction; no partial canvas/DOM updates; resync |
| A/t12/r1 → A/t13/r2 with no complete rules-dependent projection | resync, do not render partly updated permissions/status; never authorize action |
| A/tMAX → delta tick 0; snapshot B/t0 → late A/tMAX | overflow delta rejected; new epoch B snapshot accepted; old A callbacks fenced |
| mount g1 → async image/RAF scheduled → unmount → callbacks resolve | zero painting, subscriptions, focus or notice updates; dispose once |
| context lost → restore, or hidden tab with skipped ticks | graphics handles regenerated; authoritative coherent snapshot on uncertainty; DOM stays bounded and honest |
| resize twice with old RAF → latest viewport draw | invalid size callback ignored; global cell indices unchanged; no synthetic tick |
| viewport x=47/48, 95/96; missing textures | correct district seams and focus clipping; explicit accessible fallback, not unknown-material substitution |
| rapid status-only ticks; repetitive alerts | same installed revision rendered deterministically; meaningful announcements coalesced independently of transport ticks |
| command interaction on sprite/hitbox | only intent routed through pre-existing authority validation; adapter cannot persist an edit itself |

All rows are *specification/test designs*, not executed browser tests.

## Verification and open decisions

Read-only commands: `nl -ba /home/user/code/arcade-runtime/src/{sprites,ui,index}.d.ts` (individually); `git show agent/dg-scene-view-oracle-20261120:docs/architecture/scene-view-v1-contract.md`; `git show agent/dg-scene-view-oracle-20261120:tests/scene_view_contract.rs`; `git status --short`. No browser, GPU, npm, network Git, deploy or production edits.

1. Amend candidate schema to include epoch, explicit sequence continuity and typed rules-projection completeness, then make fixture oracle and wording agree.
2. Test abort/unsubscribe/dispose behavior with a pure fake scheduler; no assumptions about Arcade helper internals.
3. Independently test a semantic mirror/live-region/focus contract with static fake projections; no DOM integration claim until real browser tests become authorized.

Final checkpoint must keep these open as explicit OCP child tasks and not confuse prompt dispatch receipts with validated implementation.
