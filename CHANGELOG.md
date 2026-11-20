# Changelog

All notable changes to Dialectic Grid are documented in this file.

The project follows Semantic Versioning.

## [Unreleased]

### Release qualification (0.4.0 candidate; not yet promoted)

- Added explicit MIT license text and package links to the source repository, homepage and documentation.
- Expanded CI, Pages and tag-release Node verification to every `tests/web_*.mjs` file, including future analysis and multiplayer suites with that naming convention.
- Kept the crate at `0.4.0-rc.1` until the integrated 0.4.0 release gates pass; no stable tag, binary publication or Pages deployment is implied.

## [0.4.0-rc.1] - 2026-09-30

### Added

- Added verified browser-local recovery: every accepted create/edit/resize/import state is serialized through the same replay-verifiable document contract and restored only after hash-chain and state replay verification.
- Added non-destructive elastic grid resizing up to 24×24 cells. Expansion preserves cell coordinates; shrinking is rejected when it would discard non-empty cells, and every accepted resize is an append-only provenance mutation.
- Added a readable Markdown export containing populated dialectic cells, revision metadata, the chain tip, and the complete provenance summary alongside the existing JSON and JSONL exports.

### Changed

- Advanced the browser document schema to `dialectic-grid/web-v2` for resize provenance while retaining read compatibility with valid `web-v1` documents.
- Bounded rendered cell summaries so larger grids do not inject full 4,000-character cell bodies into every grid button or accessible name.

### Release preparation

- Advanced the crate to `0.4.0-rc.1`; full release verification is rerun after the feature slice.
- Kept operator-local `bridge.yml` out of Cargo packages instead of reintroducing it as release source after its intentional repository removal.

## [0.3.3] - 2026-09-29

### Changed

- Redesigned the static browser workspace as an editorial/cartographic dialectical instrument with the grid as the visual focus, clearer thesis → antithesis → synthesis hierarchy, stronger provenance presentation, responsive contained grid scrolling, and a deliberate mobile composition.
- Hardened browser interaction with keyboard-oriented grid navigation, selected-cell/focus semantics, safer import/export handling, touch-friendly controls, and more robust rerender behavior.

### Accessibility

- Added high-visibility keyboard focus treatment, practical 44px control targets, reduced-motion handling, AA-oriented contrast, semantic section/landmark improvements, and verified 390px/320px reflow without page-level horizontal overflow.

### Verification

- Requalified the full Rust test matrix, rustfmt/clippy, browser provenance tests, static artifact checks, and independent review of the web redesign before release.

## [0.3.2] - 2026-09-11

### Added

- Added direct parser regression coverage for empty/whitespace command input and arbitrary special-character input so the documented line-mode edge cases are release-gated explicitly.
- Added browser provenance-completeness coverage proving that every accepted cell mutation contributes exactly one record with timestamp, author, change description, revision continuity, and predecessor hash while no-op edits contribute none.

### Verification

- Requalified the complete Rust test matrix, browser provenance core, real browser create/edit/export/import workflow, narrow/mobile browser layouts, optimized CLI artifact, static web artifact, and Cargo package/publish dry-run for the release-hardening pass.
- Confirmed the existing append-only CLI provenance export still contains timestamp, author, human-readable change description, governance revision, predecessor hash, and record hash and refuses overwrite.

## [0.3.1] - 2026-09-11

### Fixed

- Restored the conventional Unix `SIGPIPE` disposition before CLI execution so an early-closing pipeline consumer terminates the producer quietly instead of triggering Rust's `Broken pipe` stdout panic.
- Added a deterministic Unix regression test that connects stdout to an already-closed pipe and requires `SIGPIPE` termination with no panic diagnostics.

### Verification

- Requalified the web provenance core, terminal/PTY command paths, persistence/audit replay, full Rust test matrix, optimized CLI artifact, static web artifact, and Cargo package as release gates for this patch release.

## [0.3.0] - 2026-09-11

### Added

- A production-ready static web target under `web/` with bounded grid creation, thesis/antithesis/synthesis cell editing, responsive interaction, verified JSON import/export, and standalone static-host deployment.
- Append-only SHA-256 provenance journals for accepted CLI world edits, including timestamp, author, human-readable change description, world/governance revisions, predecessor hash, and immutable JSONL export through `audit` / `audit export [path]`.
- Browser-side SHA-256 provenance with full state replay verification, fail-closed import on state/audit divergence, and dedicated Node regression coverage.
- Connected-district exploration additions already staged in this release candidate: deterministic hazards, roaming encounters, advisory presence, and hardened federation snapshot/reconnect behavior.

### Changed

- Session save format advances to v2 with SHA-256 whole-save integrity plus embedded edit-provenance records. Legacy v1 saves remain readable and are migrated by deterministic replay before a v2 write is allowed.
- CLI/demo edit execution shares the same audit hook so accepted local grid mutations cannot bypass provenance merely by execution mode.
- CI now verifies Rust formatting/check/clippy/tests together with the dependency-free browser core tests and static web artifact structure.
- The Workspace Bridge lint command now uses the supported executable `run` form, restoring project command discovery and release-agent coordination.
- Release version advances to 0.3.0 for the new browser target and provenance contract.

### Security

- Provenance exports use create-new semantics and refuse overwrite; imported or restored state is accepted only when the complete hash chain and replayed mutations agree.
- Browser imports now reject unauthenticated extra audit-record fields and require the declared document chain tip to match the verified provenance chain exactly.
- Bounded command input, special-character/error handling, observer restrictions, governance authorization provenance, authenticated local federation transport, and fail-closed malformed snapshot/save handling remain release gates.

### Deployment

- The web app is deployable as the contents of `web/`; the GitHub Pages workflow uploads exactly that directory after browser-core tests pass.
- The CLI remains a normal Cargo binary/package and is release-built and package-verified independently of the static web target.

## [0.2.0] - 2026-08-30

### Added

- Explicit bounded realm capabilities for world, learning, governance, interaction, and snapshot federation traffic, including default-deny restricted realms, grants, revocation, and member limits.
- A Linux AF_UNIX federation transport that authenticates peers with kernel `SO_PEERCRED` against an explicit node-identity policy before minting the existing authenticated binding.
- Bounded `DGT1` socket framing, caller-selected I/O timeouts, transport counters, safe socket-path lifecycle handling, and fail-closed malformed/truncated/oversized frame rejection.
- Regression coverage for capability enforcement and revocation, authenticated Unix transport, stale-history snapshot recovery, reconnect behavior, identity/realm mismatches, and in-flight authorization changes.

### Changed

- Federation documentation now distinguishes deterministic in-process loopback, OS-authenticated local Unix transport, and future cryptographically authenticated non-local transports.
- The current mastery graph documentation reflects the additive institutional-authority campaign node and its updated snapshot size while preserving the established semantic wire contract.
- Debug and test Cargo profiles disable incremental compilation to prevent large local compiler caches from accumulating.

### Security

- Transport reachability, Unix socket pathnames, self-asserted identity fields, and FNV checksums are explicitly not treated as peer authentication.
- Capability checks occur before send and again before receiver/assembler mutation so revocation applies to open channels and queued or in-flight frames.

### Compatibility

- Existing `DGF1`, `DGS1`, and `DGC1` semantic/snapshot wire formats remain unchanged.
- Linux `SO_PEERCRED` is a local process-principal binding only; future TCP/Tor adapters still require cryptographic peer authentication.
