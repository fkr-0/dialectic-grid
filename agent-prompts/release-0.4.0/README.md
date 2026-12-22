# Dialectic Grid 0.4.0 — Eight release lanes + two Arcade Runtime experiments

Review date: 2026-11-19 (Europe/Berlin). Evidence from local checkout `/home/user/code/dialectic-grid` at `25b4265` (`main` ahead of `origin/main` by four commits; last observed Git tag `v0.3.3`). Current `Cargo.toml` version: `0.4.0-rc.1`. These files are **staged prompts**, not executing workers or created Git branches.

## Review in brief

- Rust terminal-native connected 144×20 world, movement/builder, governance, mastery, deterministic exploration and authored 21-phase campaign.
- Semantic federation has DGF1/DGS1/DGC1 deltas/snapshots and Linux SO_PEERCRED local AF_UNIX transport; nonlocal cryptographic authentication and campaign federation are explicitly not implemented.
- Static `web/` application has SHA-256 replay-verifiable web-v2 provenance, resize/import/export/local recovery, explanatory argument analysis, and newly added optional PeerJS/WebSocket multiplayer. PeerJS signaling and optional AI calls are external trust/availability dependencies; actor IDs are not authentication.
- Baseline gates **observed passing**: `cargo fmt --all -- --check`; `cargo clippy --all-targets --all-features -- -D warnings`; `cargo test --all-targets -- --test-threads=1` (all suites, exit 0); `node --test tests/web_core.mjs` (24/24).
- Packaging list works but warns missing Cargo `documentation`, `homepage` or `repository` metadata. No top-level LICENSE file was visible. Recent web multiplayer/analysis commits are not yet reflected in `CHANGELOG.md`. Local `bridge.yml` is untracked and excluded from Cargo package; **do not overwrite/remove it**.
- No remote CI or production browser/relay verification was performed by this review. Stable release needs integration verification, coherent changelog and a final clean-tree package/tag gate.

## Independent branch map

| Lane | Suggested isolated Git branch | Exclusive primary paths | Prompt |
|---|---|---|---|
| 01 Packaging, CI and release manifest | `agent/dg-040-release-engineering` | `.github/workflows/`, Cargo/changelog | [01-release-engineering.md](01-release-engineering.md) |
| 02 Terminal interaction and lifecycle robustness | `agent/dg-040-terminal-ux` | `src/main.rs`, `src/input.rs`, terminal UI | [02-terminal-ux.md](02-terminal-ux.md) |
| 03 Campaign progression and durable recovery | `agent/dg-040-campaign-persistence` | Persistence, campaign modules | [03-campaign-persistence.md](03-campaign-persistence.md) |
| 04 Federation trust and snapshot safety | `agent/dg-040-federation-security` | `src/federation/` and related tests | [04-federation-security.md](04-federation-security.md) |
| 05 Browser model, import/export and audit integrity | `agent/dg-040-web-provenance` | `web/core.mjs` and dedicated tests | [05-web-provenance.md](05-web-provenance.md) |
| 06 Multiplayer convergence and transport failure | `agent/dg-040-web-multiplayer` | `web/multiplayer.mjs` and dedicated tests | [06-web-multiplayer.md](06-web-multiplayer.md) |
| 07 Argument analysis correctness and provider safety | `agent/dg-040-web-analysis` | `web/analysis.mjs` and dedicated tests | [07-web-analysis.md](07-web-analysis.md) |
| 08 Integrated browser accessibility and release UX | `agent/dg-040-web-ux` | `web/app.mjs`, HTML, CSS | [08-web-ux.md](08-web-ux.md) |

## Two additional experimental branches (not 0.4.0 release gates)

Arcade Runtime was inspected in its local checkout (`/home/user/code/arcade-runtime`), version `1.14.0` at `5dcc5c59`. It exposes renderer-neutral sprites/Canvas drawing, UI layout/focus composition, runtime lifecycle services and optional PixiJS 8 integration. The following experiments are intentionally isolated from the eight hardening tracks and from each other:

| Lane | Proposed experimental Git branch | Exclusive prototype ownership | Prompt |
|---|---|---|---|
| 09 Sprite world renderer / semantic adapter | `experiment/dg-arcade-sprite-world` | `experiments/arcade-runtime/world/` | [09-arcade-sprite-world.md](09-arcade-sprite-world.md) |
| 10 Sprite dialogue / quest / governance UI | `experiment/dg-arcade-sprite-ui` | `experiments/arcade-runtime/ui/` | [10-arcade-sprite-ui.md](10-arcade-sprite-ui.md) |

Both consume read-only deterministic scene fixtures. Lane 09 investigates materials/atlas/world render and optional Pixi performance; lane 10 investigates accessible sprite-based interaction panels, command intentions and state transitions. They may run concurrently using separate fixtures and agree on a scene-view seam only at integration. They are not prerequisites for 0.4.0 stable; no merge, release workflow change or dependency switch is implied.

## Coordination & integration

1. Each lane is independently implementable in its own branch/worktree; do not branch from another lane. No shared-main checkout edits by workers.
2. Lane 01 coordinates release CI/docs and integrates final tests only after branch reviews; lanes 05–07 write **distinct** Node test files because `tests/web_core.mjs` is currently shared.
3. Lane 08 owns `web/app.mjs` UI/controller seams and consumes requests from lanes 05–07, without overlapping their authoritative code.
4. Lane 03 may discover campaign state/recovery gaps; do not expand federation or UI ownership. Lane 04 maintains only established local authenticated federation boundaries.
5. Merge/review order: independent P1 repairs first (02–07), integrated UI (08) after interface notes, release gate/metadata (01) last. Each merge requires conflict-aware review and re-run of the full Rust + Node gates.
6. Final release integrator (not one of the eight concurrent authors) verifies `cargo check --all-targets`, `cargo test --all-targets -- --test-threads=1`, `cargo clippy --all-targets --all-features -- -D warnings`, `cargo fmt --all -- --check`, `node --test tests/web_*.mjs`, `cargo build --release`, `cargo package --locked`, `cargo publish --dry-run`; reviews Pages artifact and tag workflow. No tag/push/deploy without explicit approval.

The scope intentionally favors 0.4.0 stabilization over nonlocal TCP/Tor federation, multiplayer identity-server infrastructure, a new campaign protocol, or broad governance/gameplay expansion.
