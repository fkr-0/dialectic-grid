# Lane 04 — federation trust and snapshot safety (0.4.0)

OCP: DIALECTIC-GRID-04-FEDERATION-SECURITY-20261120-6083BD
Branch: agent/dg-040-federation-security (isolated managed worktree).
Baseline: 25b4265de3afcd0847f22a4fe389b73e6662857a; this exactly matched the planning main baseline. Pre-state: clean detached worktree, existing shared source checkout dirty and left untouched. Post-state: branch-local changes listed below, no shared main checkout changes, no tag/push/merge.

## Trust and threat matrix

| Boundary / threat | Actual defense and evidence | Residual scope |
| --- | --- | --- |
| DGT1 malformed magic, version, kind, empty/oversized length | 10-byte header, exact DGT1/v1, bounded payload (1..4096), failures before semantic receiver invocation; malformed/truncated/oversized fixture | no MAC or encryption |
| DGT1 drip/partial header or payload | **Fixed:** one monotonic deadline covering header *and* body, not per-syscall timeout; error closes stream; two new regression tests enforce bounded stall and atomic receiver | scheduler delay makes elapsed-time test an approximate upper bound; hostile streams may still consume one bounded timeout each |
| DGF1 v1/v2 envelope / event | version allow-list, 4096-byte envelope limit, FNV32 checksum, semantic decode; established compatibility tests | FNV detects accidental corruption only, never authenticates a peer |
| DGS1 / DGC1 snapshot and chunk | fixed magic/version, snapshot size/chunk ceilings, FNV64 checksum and lineage/cursor guards, staged assembler and install; existing fixtures exercise schema 2, 3 and 4 | snapshot is not cryptographically signed; policy history provenance depends on trusted transport and semantic validation |
| Linux peer identity | SO_PEERCRED pid/uid/gid checked against caller-configured expected credentials on connect/accept; DGF origin compared with configured remote NodeIdentity | same-process multi-node identity and expected-credential provisioning are a trusted local configuration assumption, not an attested global node ID |
| Per-kind authorization and live revocation | shared capability registry checked at send and again immediately before receiver semantic mutation or assembler push; tested for World and Snapshot on already open channels | revocation concurrent with synchronous receive is not a cross-process atomic policy transaction |
| Reorder, duplicate, diverged replica | semantic sequence/cursor and lineage validation; snapshot request/capture/install recovery; three-peer history-gap/reconnect fixture | no remote liveness, consensus or Byzantine peer defense |
| Frame confidentiality / Internet federation | none claimed | TCP/Tor, global keys, remote identity, presence publication explicitly post-0.4 |

## Wire and compatibility decisions

- Preserve established DGF1 v1/v2, DGS1 v1 schema 2/3/4, DGC1 v1 and DGT1 v1 tags. No migration or tag change.
- Preserve 4,096-byte DGT1 payload maximum and 30-second maximum configured I/O timeout. A frame now has one end-to-end timeout budget, including fragmented header and payload.
- Rendered frame bytes counter remains zero in the existing real Unix three-peer test; federation transports semantic deltas and snapshot chunks, not pixels.
- Any FNV32/FNV64 checksum/content hash or lineage hash in this path is a non-keyed accidental-corruption/consistency check, **not authentication**. Authentication for local transport comes from SO_PEERCRED plus externally trusted node-to-credential policy.

## Reproducible verification

| Command | Exit | Evidence |
| --- | --- | --- |
| `cargo test --test federation_unix_transport -- --test-threads=1` | 0 | 7 passed, including two new tests |
| `cargo fmt --all -- --check` | 0 | final rerun after rustfmt; initial run exit 1 due formatting of new match guard, corrected |
| `cargo check --all-targets` | 0 | all targets compiled |
| `cargo clippy --all-targets --all-features -- -D warnings` | 0 | warnings denied |
| `cargo test --all-targets -- --test-threads=1` | 0 | complete broad suite, no failed target |
| `node --test tests/web_*.mjs` | 0 | 24 passed, 0 failed |

No pre-existing test failure observed. No production dependencies added.

## Changed paths and integration

- `src/federation/transport/unix.rs`: enforce aggregate read-frame deadline and accurately classify partially closed headers as truncated.
- `tests/federation_unix_transport.rs`: partial-header atomicity and bounded trickle-timeout regressions.
- `docs/release-review/04-federation-security.md`: this evidence.
- `docs/release-review/04-federation-followups/*.md`: three distinct executable OCP follow-up prompts; they are not dispatched while operator resource admission is fail-closed.

No change needed to `src/governance.rs` or `src/world.rs`; release integrator should merge this isolated branch after other lanes touching no federation files, then independently rerun all release gates. Follow-up stream tests touching the same test file should be sequenced after this branch, not cherry-picked blindly.

## Residual risks and post-0.4 auth seam

The only authenticated transport provided is Linux local AF_UNIX with configured credential-to-node mapping. This does **not** establish Internet federation, cross-host identities, secure presence, or mutual authentication of arbitrary nodes. Future nonlocal transport must introduce a separately reviewed credential/key enrollment and rotation authority, bind its authenticated remote principal to `NodeIdentity` and realm before constructing `AuthenticatedPeerBinding`, validate per-kind capabilities per receive and before install, and specify replay/channel-generation and revocation semantics. Do not reuse FNV checksums as MACs.

Three independent verification prompts are preserved under `docs/release-review/04-federation-followups/`: credential/node binding, snapshot/schema compatibility, and stream atomicity. `chatgpt-ops status` reported `operator.admission.allowed=false`, `reason="resource health policy blocks admission"`, `concurrent_window_cap=0`; dispatch intentionally deferred without bypass. A subsequent operator can run those exact prompt files once resource admission recovers.
