# Dialectic Grid — feature-gap and integration review (2026-11-20)

## Scope and evidence

Inspected `/home/user/code/dialectic-grid` HEAD `25b4265` on `main` (four local commits ahead of `origin/main` at inspection), `Cargo.toml` version `0.4.0-rc.1`, `README.md`, `docs/ROADMAP.md`, `docs/FEDERATION.md`, `docs/MULTIPLAYER.md`, `docs/MAIN_CAMPAIGN.md`, Rust modules and browser sources. Read ten independent release/experiment prompts under `agent-prompts/release-0.4.0/`. The target checkouts do not contain a root `AGENTS.md` or `DESIGN.md`; the operator's `chatgpt-tooling/AGENTS.md` and applicable operator/fleet skills were consulted. No production browser, relay, deployment, hardware or public CI tests were run. Prior stage report `agent-prompts/release-0.4.0/README.md` notes green Rust/Node checks on 2026-11-19; this review independently reran the Rust test suite (exit 0) and documents further gates as follow-up.

This review separates **implemented** source surfaces, **explicitly absent** roadmap features, **risk hypotheses** to falsify, and **unverified deployment**. It is not a claim that all 0.4.0 tracks have shipped or that a user-facing multiplayer service is secure.

## Verified baseline worth keeping

- Terminal Rust world is authoritative: 144 by 20 cells, three typed districts, deterministic 48-column camera window, edit collision, action-clock hazards/encounters, bounded material IDs, governance-revision-tagged edits and signed-off raw terminal cleanup.
- Knowledge path has reproducible RSA/ElGamal/public-key synthesis and semantic mastery, with a substantial 21-phase civic campaign. A full runnable narrative exists; expansions should not destabilize its historical resource/authority boundaries.
- DGF1 semantic events, DGS1 snapshots, DGC1 chunks, DGT1 local framing and DGPX advisory presence are compact and bounded. Linux local process trust via SO_PEERCRED plus live realm capabilities are implemented; remote trust is not.
- Browser web-v2 has SHA-256 predecessor-chained replay-verified mutation/audit history, local persistence and import/export, analysis, optional multiplayer and static deployment without a bundler.
- Arcade Runtime 1.14.0 offers renderer-neutral scenes, sprites, deterministic clocks, UI inputs and optional Pixi 8; it is an optional consumer, never an authority replacement.

## Prioritized gap matrix

| Priority | Gap | Current evidence | Release decision / acceptance |
| --- | --- | --- | --- |
| P0 0.4 stable | Reproducible release gates, manifest, packaging, CI, changelog, license/metadata | `agent-prompts/release-0.4.0/README.md` reports Cargo metadata warnings, missing standalone LICENSE and lagging change notes | Lane 01; all Rust/Node suites, Cargo package/publish dry run and CI parity; no tag until reviewed |
| P0 0.4 stable | Terminal resilience and atomic campaign recovery | Existing `src/input.rs`, `src/main.rs`, `src/persistence.rs`; roadmap notes command replay is not unified world/campaign/player atomic persistence | Lanes 02/03; corrupt/truncated journal recovery, saved-branch replay and PTY tests |
| P0 0.4 stable | Federation trust/snapshot malformed-input qualification | `docs/FEDERATION.md` documents fixed local SO_PEERCRED identity and fail-closed snapshot logic | Lane 04 plus independent governance/snapshot authority oracle; local-only trust explicitly retained |
| P0 0.4 stable | Browser integrity, collaboration convergence and accessible control path | `web/core.mjs`, `web/multiplayer.mjs`, `web/app.mjs`, `docs/MULTIPLAYER.md` | Lanes 05–08; hostile import/disconnect/replay, focus/keyboard/resize and deterministic conflict tests |
| P1 next feature | Cryptographic nonlocal federation over TCP/Tor | `docs/ROADMAP.md` explicitly defers it; FNV is integrity only; SO_PEERCRED is local | New separately threat-modeled mutual TLS/Noise identity and capability binding; adversarial integration tests before any remote use |
| P1 next feature | Authenticated multiplayer actor identity, room membership and relay | `docs/MULTIPLAYER.md` says actor IDs are session labels, PeerJS signaling and optional relay rely on external services | Define authenticated admission + reconnect/replay/host migration + bounded room lifecycle; avoid conflating SHA-256 audit with actor authentication |
| P1 next feature | Single versioned atomic recovery across campaign/world/exploration/player | `docs/ROADMAP.md` explicitly distinguishes local exploration rewards from federated authority | Schema/versioned atomic snapshot + migration and crash/restart tests; explicit local-vs-realm boundary |
| P1 next feature | Rust semantic view export to optional Arcade renderer | Experiments 09/10 specify unstable read-only scene-view hypothesis; no frozen exporter in current release contract | Independent scene-view fixture, versioning, ordered deltas and negative tests; renderer cannot assert collision/revision authority |
| P1 next feature | Platform/browser/mobile certification | Static browser and optional remote signaling; review report has no production mobile/relay proof | Physical iOS Safari + Android Chrome, keyboard, screen readers, touch/focus, offline/online, responsiveness, long-session telemetry |
| P2 extended | Broader knowledge packs and synthesis | Public-key slice implemented; `docs/ROADMAP.md` lists philosophy/coding/art/rap/literature/SF packs | Authored data packs with explicit scoring/versioning, transparent mastery prerequisites, independent E2E |
| P2 extended | Participatory governance mechanisms and legitimacy | Local electorate, simple majority/supermajority implemented; roadmap lists approval/ranked/liquid/quadratic and identity-backed electorate | Mechanism modules separated from rule application; eligibility, sybil-resistance and authority constraints tested |
| P2 extended | Coop world events, encounter variety and resource provenance | District hazards/contacts are locally deterministic; roadmap explicitly leaves federation of exploration state undecided | Decide semantic ownership before federating, then cooperative mitigation and bounded content |
| P2 extended | Divergence recovery and operator remediation | Current snapshot path deliberately cannot unilaterally erase a halted divergent replica | Explicit witnessed reset/appeal workflow with audit/rollback tests |
| P2 extended | Optional 2D sprite/quest UI | Terminal source is authority; graphics lanes 09/10 are experimental | Ship independently only when read-only adapter, determinism/performance, accessible DOM fallback and lifecycle cleanup qualify |

## Integration dependencies and protection rules

1. Stabilize lanes 02–07 as isolated branches; lane 08 consumes the agreed web seams, lane 01 integrates release evidence last.
2. Do not merge graphic experiments into 0.4.0; evaluate optional renderer 09 and UI 10 against an explicit scene-view seam, not against private Rust internal structs.
3. Keep local process trust, browser room membership, governance voting eligibility, and semantic provenance four separate concepts. Hashes detect tampering/divergence, not signer authority or legitimacy.
4. Keep transport packet bounds, retained-history cursor semantics, snapshot lineage, world/rules revision and campaign resource conservation as hard invariants.
5. OCP receipts show dispatch only; every branch requires changed-file inspection, independent tests, integration validation and a canonical checkpoint before release.
6. The explicit 2026-11-20 three-oracle follow-up prompts are: `prompts/20261120-dg-room-provenance-identity-oracle.md`, `prompts/20261120-dg-governance-snapshot-authority-oracle.md`, `prompts/20261120-dg-arcade-scene-seam-contract.md`.

## Current operator blocker

The first release-engineering attempt initially failed before browser delivery with `CDP Browser.getWindowForTarget: No target with given id`. Its later canonical task receipt confirmed a separate successful delivery and state `running`; do not replay this task. At later observation host memory reached 94.49% against the configured 88% ceiling, so do not grow physical browser capacity or override the guardrail. Other release lanes can be admitted as high-priority held drafts; their `draft` state is not dispatch. The ten prompt files are preserved.

## Decisions still needed before a 0.5 design freeze

- What is the canonical identity provider for remote federated realms and web browser rooms?
- Which exploration/campaign resources become cross-realm authoritative, and which stay player-local?
- Should game content ship as signed/versioned semantic challenge packs with independent presentation translations?
- Is Arcade Runtime an optional browser-only presentation consumer or also a live editor/authoring bridge?
- What resource/latency/CI hardware tiers define a supported browser and mobile release?

