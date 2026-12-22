# Scene View v1 — candidate read-only renderer seam

Status: **proposed contract and fixture oracle**, not a production Rust export, not a network wire format. Both Arcade Runtime experiments (09 world and 10 UI) are read-only consumers; their implementations are outside this task.

## Authority boundary and source provenance

`src/world.rs` currently exposes `Coord { x: i32, y: i32 }`, `WORLD_WIDTH=144`, `WORLD_HEIGHT=20`, `DISTRICT_WIDTH=48`, `DISTRICTS`, `MaterialId` 1–8, `World::tile`, `World::revision`, `WORLD_HAZARDS`, and `EditEvent` (`base_revision`, `revision`, optional historical `governance_revision`, `changes`). `src/game.rs` owns the player/session and governance state; `src/exploration.rs` owns `ExplorationState::tick`, ambient phase, hazard pressure, and cycle-based `roaming_encounter`. `src/render.rs` currently renders a terminal frame and clips its map lane to 48 cells. No source inspected exports the proposed scene-view snapshot/delta. In particular, an exploration tick is **not** a federated transport sequence, and a world revision is **not** a governance revision.

The exact public Arcade Runtime entrypoint declarations inspected were `/home/user/code/arcade-runtime/src/sprites.d.ts` (sprite geometry, manifest normalization, frame resolving and Canvas drawing) and `src/ui.d.ts` (Canvas UI primitives, safe area, focus, accessibility preferences, text measures and notices). Neither declares Dialectic Grid scene ingestion, an authority-bearing world implementation, or collision evaluation. Adapter mapping is future work, not claimed compatibility.

## Proposed logical schema (not implemented as Rust types)

All integers are finite, unsigned except global coordinates. IDs and values use canonical ASCII bytes. A snapshot is one coherent immutable read of authoritative game state; do not compose it by independently polling mutable subsystems.

| Field | Contract | Ownership |
|---|---|---|
| `schema` | Literal `scene-view-v1`; reject unknown major | Presentation protocol |
| `world` | `width=144`, `height=20`; global `x=0..143`, `y=0..19` | World |
| `districts` | Ordered `cypher-yard:[0,47]`, `archive-annex:[48,95]`, `signal-vault:[96,143]`; each full height | World |
| `materials` | Fixed stable IDs 1 concrete, 2 brick, 3 ink-wall, 4 crate, 5 neon-grid, 6 study-mat, 7 archive-steel, 8 cipher-glass | World |
| `tiles` | Exactly 2880 material IDs in global row-major order; compact fixture shorthand `fill` plus sorted overrides expands to this | World, read-only |
| `viewport` | Global top-left `(x,y)`, positive width ≤48 and height ≤20, wholly inside world; client clips overlays to it but retains global coordinates | View/session presentation |
| `player` | Nullable global coordinate, never an authority for moving/colliding | Game/session projection |
| `hazards` | Stable ID, global coordinate, kind, active/pressure display state; world hazard identities fixed, activity derived from exploration phase | World + local exploration |
| `encounters` | Stable per-cycle view ID, kind, global coordinate, claim/visibility display state | Local exploration, not federated |
| `world_revision` | Monotone authoritative world edit revision | World |
| `rules_revision` | Governance revision used for projection, not a permit token | Governance |
| `render_tick` | Monotone **presentation** sequence for this producer, even when revision unchanged; not world, federation, or gameplay time | Adapter-local |

For wire or JSON implementations: bound arrays (≤2880 tiles, ≤5 hazards, ≤3 visible roaming encounters, ≤3 districts), string length (≤96 bytes per ID), and complete encoded message size (≤32 KiB); reject duplicate IDs, unknown materials, invalid dimensions, unbounded inputs and inconsistent district boundaries before exposure to consumers. Canonical material decoding is strict; unknown IDs are an error, **not** silently mapped to concrete. A renderer may draw an explicit noninteractive placeholder only after the adapter reports an error, without installing that scene.

## Delta semantics

Candidate delta: `(schema, base_render_tick, render_tick, base_world_revision, world_revision, base_rules_revision, rules_revision, ordered_cells, replacement_overlays?, player?, viewport?)`. Cells are `(x,y,before_material_id,after_material_id)` sorted by `(y,x)`, with no duplicates, coordinates in the **global** realm and strict `before` preconditions. `base_render_tick` must equal the installed tick; `render_tick` must be strictly greater. World/rules revisions cannot rewind. When world revision increases, a nonempty changed-cell list and a +1 world revision are required in this v1 proposal; no-op presentation deltas must keep world revision unchanged and carry zero changed cells. A rules revision may increase independently but must be explicitly supplied. Every changed cell is validated against the *old* snapshot, then all changes install transactionally; any violation leaves the prior scene and tick untouched. Governance authorization remains checked by existing game/federation code, **never** by this delta adapter.

Missing deltas (tick gaps) and stale or reordered deltas must trigger a new coherent full snapshot; do not repair by guessing tiles, interpolation, replaying out of order, or applying partly. Same-version deltas are not authoritative; clients may independently skip visual frames while retaining strict source ordering. Renderer never sends scene edits back as authority: input goes through existing command/game validation, governance and federation boundaries. Graphics animations, caches, particles, collision meshes, focus and hitboxes are disposable derivations.

## Fixture oracle and independent consumers

`fixtures/scene-view-v1/*.scene` is a **test-only compact textual oracle**, not a Rust API export and not a published network format. Lines are `key whitespace arguments`, comments start with `#`; `cell x y material` overrides `fill`, and `change x y before after` describes a delta. Global row-major flattening uses `index=y*144+x`, so `(143,19)` is index 2879. `kind snapshot|delta` governs required fields. A fixture with `expect reject` must fail as a complete transaction. The test intentionally uses no new production dependencies.

- Lane 09 consumes immutable tiles, district seams and visual overlays for world sprites. It must not infer collision, ownership, authorization or material buildability from sprite geometry.
- Lane 10 consumes viewport, player/encounter textual labels, focus and accessible HUD/status. Canvas has no implicit accessibility tree: maintain a semantic DOM or text-mode mirror, keyboard focus order, high contrast/reduced motion and status change announcements without granting the canvas world authority.
- Both must tolerate context loss, resize, tab suspension and unmount: cancel animation frames and subscriptions, release GPU/canvas resources and caches, and request an authoritative new snapshot after uncertain delta continuity. Rendering should remain deterministic from the same scene and local presentation preferences; animation never advances game state.

## Verification and checkpoint

```
cargo test --test scene_view_contract
cargo fmt --all -- --check
```

Canonical parent task: `DIALECTIC-GRID-20261120-DG-ARCADE-SCENE-SEAM-CONTRACT-20261120-44C4FF`, baseline `25b4265de3afcd0847f22a4fe389b73e6662857a`, isolated branch `agent/dg-scene-view-oracle-20261120`. Final evidence belongs in its exact `agent_checkpoint`. This oracle does not assert that an export function, JSON serializer, browser bridge, or Arcade Runtime adapter has been implemented.
