# Scene-view v1: independent API and accessibility seam review

2026-11-20 · OCP `DIALECTIC-GRID-SCENE-VIEW-FU-API-20261120-20261120-E63A20`

Scope: read-only examination of the candidate contract at commit `c91888f` (`agent/dg-scene-view-oracle-20261120`) and the four Rust sources on baseline `25b4265`, plus the exact two Arcade Runtime declaration entrypoints. The contract is not on `main`; it was read with `git show agent/dg-scene-view-oracle-20261120:docs/architecture/scene-view-v1-contract.md`. No browser, GPU, npm, CDN, application or runtime was exercised.

## Confirmed source facts

| Claim / seam | Evidence | Result |
| --- | --- | --- |
| Global 144×20 starter grid, three 48-wide districts | `src/world.rs:30-32,37-80,91-124,593-605`; terminal map `src/render.rs:7,179-190,438-445` | Correct for `World::starter`, not a general `World` invariant: `World::new(width,height,...)` accepts other dimensions at `src/world.rs:575-581`. A scene adapter must explicitly reject noncanonical world dimensions or document its starter-world-only scope. |
| Stable eight material discriminants | `src/world.rs:219-256` | IDs 1–8 are explicit. The loose source `from_key` aliases must not become a permissive wire decoder; contract strict-ID requirement is a new adapter rule. |
| World revision distinct from governance revision | `src/world.rs:403-416,773-775,962-1003`; `src/game.rs:148-164` | Correct. `EditEvent.governance_revision` is optional for legacy events; the contract's `rules_revision` requires a projection policy, not just a direct mapping from all history. |
| Hazard and encounter semantic overlays | `src/world.rs:124-159,477-508`; `src/exploration.rs:83-91,245-265,288-306,594-628`; `src/game.rs:2909-2916` | Five fixed starter hazard IDs; encounter identity must include district and cycle. Active/pressure and claim state require coherent exploration sampling. |
| Render overlay precedence | `src/render.rs:214-236` | Current terminal priority is player > landmark > fixture > hazard > roaming encounter > material. Contract does not specify compositing/priority; separate sprites could obscure semantic entities. Define a deterministic presentation ordering or explicit layer priorities. |
| Viewport vs global coordinates | `src/render.rs:7,179-190,426-445`; `src/world.rs:30-32` | Terminal lane caps map cells at 48 but scrolls over the 144-wide global world. World, district seams, edits and overlays must remain global; viewport clipping is a drawing operation only. Terminal's vertical visible rows can be under 20. |
| No production scene API | `src/world.rs`, `src/game.rs`, `src/render.rs`, `src/exploration.rs`; candidate contract first/last paragraphs | Confirmed: snapshot/delta shape, render tick and serializer are proposals, not a Rust export. The fixture test implements a test-local parser rather than a production bridge. |

## Arcade declaration observations

- `/home/user/code/arcade-runtime/src/sprites.d.ts:1-66` reexports sprite types, manifest validation, frame resolution, Canvas drawing and visible-scale helpers from `./index.js`. It does **not** export a Dialectic Grid scene loader, DOM accessibility mirror, world authority, renderer lifecycle owner or collision adjudicator.
- `/home/user/code/arcade-runtime/src/ui.d.ts:1-46` reexports focus navigators, accessibility preferences, safe-area and text layout, notices and Canvas UI draw functions. It does **not** declare semantic DOM creation, `aria-live` management, keyboard event wiring or unmount/context-loss resource cleanup. A reexport is existence evidence, not proof that caller signatures or behavior are compatible; inspecting `index.d.ts` and host-only typechecking is a separate integration task.
- Rendering assets, canvas/GPU contexts, event listeners, requestAnimationFrame handles, text/atlas caches and focus state belong to the consumer. Nothing in these entrypoints transfers authority to `@arcade/runtime`; render-derived hitboxes are not `World::is_passable` (`src/world.rs:853-855`) and cannot authorize input (`src/game.rs:2040-2059`).

## Corrections required before consumers rely on v1

1. **Tick-gap contradiction (P1):** the contract's delta paragraph accepts any `render_tick > base_render_tick`, while the next paragraph says missing deltas / tick gaps mandate a full snapshot. Specify `render_tick == base_render_tick + 1` (with overflow rejection) for contiguous deltas, or explicitly allow coalesced presentation frames with a gap-proof sequence/epoch contract. A consumer cannot infer continuity from the current proposed inequality.
2. **Noncanonical world size (P1):** phrase `width=144,height=20` as an adapter precondition on canonical game sessions; do not imply `World::new` is fixed-size. The terminal's 48-cell lane is not a global map width or an exact 48×20 visible viewport at every terminal size.
3. **Overlay and focus specification (P1):** define stable overlay layering, viewport clipping, semantic labels, keyboard focus restoration upon replacement/unmount, a text-mode map/status equivalent, announcement throttling, high contrast and reduced motion. `createFocusNavigator` is a utility, not a browser accessibility tree.
4. **Cleanup and recovery (P1):** require idempotent unsubscribe/RAF cancellation, listener removal, cache invalidation, canvas/context disposal and full snapshot resynchronization following context loss or uncertain ordering. These are consumer obligations; neither `sprites.d.ts` nor `ui.d.ts` exports a turnkey lifecycle function.
5. **Projection epoch and rules provenance (P2):** `render_tick` is adapter-local and must be scoped to producer/session generation. Define reset/overflow behavior. `rules_revision` is not an authorization token and should derive from a coherent game/governance read. A transiently mixed player, exploration and world sample must never be shipped as a valid snapshot.
6. **Fixture test coverage (P2):** current test-local `canonical_bytes` establishes deterministic reencoding within a toy parser, not a production serializer. Add contract-level tests for max-size input, duplicate overlay IDs, viewport-edge clipping, tick gap, epoch reset, focus restoration and teardown idempotence when the real adapter exists.

## Host-only verification

- `rg -n 'focus|accessibility|context|release|drawArcade|createFocus|export' /home/user/code/arcade-runtime/src/{sprites,ui}.d.ts` — PASS: checked actual reexport lists.
- `cargo test --manifest-path /home/user/.ws-bridge/worktrees/dialectic-grid-28552954/Cargo.toml --test scene_view_contract` — PASS, 4/4 tests.
- `cargo fmt --manifest-path /home/user/.ws-bridge/worktrees/dialectic-grid-28552954/Cargo.toml --all -- --check` — PASS.
- Runtime integration, DOM assistive-technology audit, Canvas context-loss execution and GPU teardown: **not tested**, deliberately outside host-only scope.

## Remaining risks and scoped follow-ups

1. Independent declaration resolution/typecheck against `index.d.ts` and actual entrypoint export map; report valid signatures without installing dependencies.
2. Static accessibility acceptance matrix for text mirror, focus restoration, live-region announcements and reduced-motion; no browser execution.
3. Host-only lifecycle/continuity threat model for unmount, context-loss, stale callbacks and tick gaps; tests as specification, no production edits.

The parent contract is a useful **candidate** but is not yet a consumer-ready authoritative serializer/API. No source files, Arcade Runtime or experiments were changed in this review.
