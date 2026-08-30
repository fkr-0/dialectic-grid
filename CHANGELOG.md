# Changelog

All notable changes to Dialectic Grid are documented in this file.

The project follows Semantic Versioning.

## [Unreleased]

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
