# Lane 09 (experimental): Arcade Runtime sprite world renderer

Branch: `experiment/dg-arcade-sprite-world`
Status: **agent prompt only; not dispatched**
Priority: P3 research; independent of 0.4.0 stable release

## Shared experimental contract

- Parent project: `/home/user/code/dialectic-grid`, planning baseline `25b4265` / `0.4.0-rc.1`. Dependency project: `/home/user/code/arcade-runtime`, inspected at `5dcc5c591e8dc96b5d65214a375ecb0deacf5857`, package `@arcade/runtime` version `1.14.0`. Recheck both HEADs, API/export contracts and working-tree instructions at execution time.
- This is an **opt-in research branch**, not a release blocker, not a replacement for Rust terminal output, and not a request to merge Arcade Runtime into the Rust crate. Use an isolated Git worktree on the named branch, not the shared main checkout. Do not modify Arcade Runtime itself, the existing static `web/`, Rust gameplay authority, release workflows or another lane's files without a separate integration decision.
- Derive read-only presentation from deterministic, versioned **semantic view fixtures**. No pixel buffer, sprite, animation or UI focus state may become game authority or be written back as world/federation semantics. Keep the existing 144×20 world and 48×20 viewport semantics; preserve material, district and coordinate IDs. Treat any prototype-only scene-view shape as explicitly unstable until a Rust-side export contract is reviewed.
- Prefer `@arcade/runtime/sprites` renderer-neutral APIs (`normalizeArcadeSpriteManifest`, `drawArcadeSpriteCanvasFrame`, manifest/clip tools) and `@arcade/runtime/ui` for UI composition/focus; consider `@arcade/runtime/pixi` only if justified by measurable benefits. `@arcade/runtime/core` owns loop/lifecycle; the consumer owns domain semantics. Confirm exact signatures from installed `src/*.d.ts` and docs; never guess deprecated exports.
- Keep the prototype locally reproducible without remote APIs, CDN assets, tracking or networked rooms. Use original or openly licensed sprites with a documented provenance manifest. Support missing texture fallback and explicit teardown. Preserve accessibility through semantic DOM/text equivalents and reduced-motion preference; a canvas alone does not make controls accessible.
- Deliver runnable instructions, deterministic tests, real screenshots or captured frames, measured performance including environment/hardware, explicit known gaps, and a branch-local `docs/release-review/09-arcade-sprite-world.md`. No tag, push, publication, production deploy or main merge. Coordinate interface requirements with the sibling experimental branch, not by editing its owned paths.

## Exclusive ownership

`experiments/arcade-runtime/world/**`, `docs/release-review/09-arcade-sprite-world.md`. Read `src/world.rs`, `src/render.rs`, `src/theme.rs`, `src/game.rs`, `src/exploration.rs` and current Arcade Runtime docs read-only. Do not change `experiments/arcade-runtime/ui/**` or sibling lane-10 assets/tests.

## Goal

**Prove whether a sprite-based 2D world view can render Dialectic Grid faithfully and efficiently using Arcade Runtime**, while Rust remains authoritative. This is the renderer/asset/integration feasibility lane, not a full UI redesign.

## Implementation hypothesis and experiments

1. Inventory existing `MaterialId`, terrain, district seams, world-owned hazards, entity overlays, player position, viewport follow, collision and Grid Pulse presentation. Derive a versioned read-only `scene-view-v1` JSON fixture from public deterministic states. Separate sourced semantics from prototype-only visual fields. Explicitly identify missing Rust export seams without adding one to release code.
2. Make a small original sprite atlas (for example 16×16 tiles plus animated player, contacts and hazard overlays), with a validated Arcade sprite manifest, stable material/semantic ID mapping and documented asset licensing/hash. Support resolution-independent integer scaling, nearest-neighbor rendering, missing frames, atlas bounds and fallback glyphs.
3. Build an independently runnable local Canvas2D prototype using verified `@arcade/runtime/sprites` frame addressing and drawing. Keep a fixed 48×20 visible viewport over a 144×20 semantic world, demonstrate movement, collision feedback, district crossing, live build edit/delta replay and animated Grid Pulse **without making renderer-side movement authoritative**. An optional PixiJS-8 renderer may be A/B tested behind an adapter; do not require it in the minimal path.
4. Implement dirty-cell/dirty-layer invalidation, viewport clipping, input/render separation and lifecycle cleanup. Compare full redraw with incremental paths; measure p50/p95 frame duration, load time, draw calls, memory/texture footprint at 48×20, 144×20 and narrow/mobile scale, labeling machine, browser and methodology. Do not invent measured performance.
5. Formalize the minimal `SceneViewAdapter` (read-only snapshot + ordered semantic deltas + tick), with validation of malformed dimensions, unknown materials, revisions, out-of-range coordinates, duplicated cells and mismatch. Export a tiny fixture/schema/example for lane 10 to consume; put any cross-lane seam request in the handoff report.

## Acceptance

- [ ] Reproducible local demo with no remote resource fetch; representative scene screenshots and an original sprite provenance/manifest.
- [ ] Automated tests show deterministic frame selection and exact material/coord mapping, clipping/scale invariance, no semantic mutation, fail-closed malformed scene inputs and cleanup/restart.
- [ ] Recorded benchmark table compares at least baseline Canvas full redraw and bounded incremental redraw; Pixi only if used and directly comparable.
- [ ] `docs/release-review/09-arcade-sprite-world.md` documents what is proven, unsupported/missing Rust export seam, memory/perf budget and a minimal integration contract.
- [ ] Branch confined to exclusive paths; no main/API protocol changes, no release gate impact.

## Handoff

Provide commit SHA, changed paths, tests/exits, manifest hashes, screenshots, measurements, accessibility fallback contract and a succinct recommendation: **adopt as optional renderer / research further / reject** with evidence. Do not dispatch other workers or merge.

## Campaign-specific operator override

The following user-mandated contract takes precedence over prior lane handoff text that forbids all child dispatch; delegate only substantial independent findings, and keep all existing branch and safety boundaries.

## MANDATORY RECURSIVE DELEGATION CONTRACT (propagate verbatim in every child) Read
/home/user/code/chatgpt-tooling/packages/chatgpt-operator-skill/SKILL.md and
/home/user/code/chatgpt-tooling/packages/chatgpt-fleet-skill/SKILL.md. Use canonical
chatgpt-ops / ChatGPT ABC operator dispatch yourself, not improvised browser clicks or
legacy queue files. When you identify a substantial independent operation field that
cannot be exhaustively solved within your bounded job, dispatch 2-8 narrowly scoped
child agents with explicit ownership, acceptance criteria, evidence and followup tasks.
Prefer 2 initially, respect physical fleet capacity, queue rather than blind browser
growth, avoid duplicate/ambiguous replay. Delegate when justified, not to create
recursion for its own sake; leaf-sized work can be completed directly. YOU MUST COPY
THIS ENTIRE RECURSIVE DELEGATION CONTRACT INTO EVERY CHILD PROMPT and require every
child to propagate it unchanged to its children. Retain integration responsibility:
worker receipt is not completion, inspect artifacts/tests, dispatch corrective followups
and record durable checkpoints. No child may exceed the hardware safety boundaries
above. Use operator skill yourself even if workers are not needed, for task/checkpoint
evidence.

SPECIAL CAMPAIGN RULE: Dispatch AT LEAST THREE actual distinct follow-up ChatGPT ABC
operator OCP prompts based on your own investigation, with precise narrower ownership,
tests and verifiable deliverables; copy this entire section unchanged into all three.
Prefer independent verification, edge-case tests, integration seam checks over competing
source edits. Where dispatch is fail-closed due to permissions or fleet capacity,
preserve 3 fully executable, uniquely identified prompt files and report the exact
blocker rather than bypassing the operator. Do not recursively generate duplicate or
low-value tasks just to reach a count.
