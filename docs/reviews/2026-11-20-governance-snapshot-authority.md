# Governance/snapshot authority oracle — 2026-11-20

Baseline: `25b4265` (`0.4.0-rc.1`). Independent integration lane;
`src/federation*` and existing federation tests were not edited.

## Findings

1. **Historical authorization survives catch-up (verified).** An accepted
   max-edit=8 proposal at governance revision 1 authorizes a six-cell edit.
   A later accepted max-edit=4 proposal at revision 2 does not invalidate that
   earlier edit. A cold receiver installing the authenticated source snapshot
   reproduces the same world, current rule deck, and revision-1 historical
   rule deck.
2. **Lineage mismatch is atomic (verified).** A snapshot with a forged base
   lineage hash fails `SnapshotBaseMismatch`; world, governance and cursor
   remain unchanged. The existing federation tests additionally reject
   malformed images, source-origin mismatch, and local branching.
3. **Queued governance revocation is live (verified).** A source with a
   governance capability can queue an event; revoking that capability before
   delivery causes `CapabilityDenied` with no state or cursor advance.
   Existing `federation_capabilities` separately tests queued world events
   and snapshot chunks.
4. **Transport identity is not voter identity (verified by interface).**
   The transport source is a `NodeIdentity` with realm capabilities;
   governance membership is a separate set of player strings. A source node
   authenticating to loopback does not enter the `local-player` electorate.
   Linux `SO_PEERCRED` establishes only local process identity, never a vote.
5. **Checksums are not authentication.** FNV content checks detect accidental
   corruption. Snapshot authorization relies on the authenticated binding,
   realm/capability checks, cursor/lineage, and local semantic fingerprint.

## Missing public authority seam / protocol gates

The public API has no operator-authorized reset ceremony for a halted
divergent replica. Ordinary `SnapshotReceiver::install` correctly rejects
the halted state. A future reset must require:

- an authenticated administrator/realm authority distinct from a voter or
  transport principal, with epoch/realm and target-replica scope;
- explicit source selection and quorum or operator approval policy, including
  a signed/auditable reset decision and fresh epoch/nonce anti-replay;
- before-state evidence (halt reason, old cursor, lineage fingerprint),
  a bounded candidate snapshot and source authority proof;
- atomic install or complete rollback, clearing old pending buffers only after
  validation, with a new lineage/epoch root and durable audit record;
- fail-closed handling of stale, omitted, forged, cross-realm, conflicting
  ancestry and repeated reset tickets.

No `reset_divergence(authorization, snapshot)` API or equivalent ceremony
exists at this baseline; manufacturing such authority inside an integration
test would be misleading. The candidate negative fixture is a receiver
halted by a conflicting world before-state followed by a well-formed
authenticated snapshot: expected `SnapshotError::Halted` and no mutation.
This belongs in a distinct design/implementation lane, not a test-only bypass.

## Evidence and scope boundaries

Commands in isolated worktree `agent/dg-governance-authority-oracle-20261120`:

- `cargo test --test integration_governance_authority_oracle`: 2 passed
- `cargo test --test federation_capabilities`: 3 passed
- `cargo test --test federation_snapshot`: 6 passed
- `cargo test --test federation`: 8 passed
- `cargo fmt --all -- --check`: passed

The added tests exercise a direct public `SnapshotImage` installation and
an in-process authenticated capability queue. They do **not** prove nonlocal
crypto, voter enrollment, administrator reset authority, or complete
attack-resistance against a malicious but authorized source. Those are
separate unresolved design gates.
