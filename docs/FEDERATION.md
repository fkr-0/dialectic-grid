# Semantic federation transport

Dialectic Grid federation replicates **semantic state transitions**, never rendered terminal frames. The semantic wire remains dependency-free: `DGF1` carries bounded semantic deltas and `DGS1`/`DGC1` provide bounded snapshot catch-up. `AuthenticatedLoopbackAuthority` still supplies the deterministic in-process seam, while Linux now has a real AF_UNIX adapter that uses kernel `SO_PEERCRED` credentials to satisfy an explicit node-identity policy before it may mint the same private authenticated binding. Non-local transports still require a cryptographic peer-authentication seam before they may reuse this byte boundary.

## Authority boundary

```text
local Game / World / Knowledge / Governance
          |
          | semantic event only
          v
  SemanticJournal
          |
          | DGF1 event / DGS1 snapshot -> DGC1 chunks
          v
 deterministic fault link / authenticated loopback / Linux SO_PEERCRED Unix socket
          |
          v
  SnapshotReceiver -> ReplicaReceiver
          |
          +--> World::apply_delta
          +--> federated LearningEvent replay + ReviewSchedule + MasteryState
          +--> InteractionEvent replay -> mastery synthesis + entity + trust state
          +--> GovernanceState::apply_event -> WorldRules

terminal renderer <----- local semantic state only
```

No ANSI sequence, glyph buffer, terminal width, theme token, viewport, or rendered line exists in the federation payload. `BandwidthCounters.rendered_frame_bytes_sent` and `TransportCounters.rendered_frame_bytes_sent` are therefore structurally zero; only encoded semantic envelopes or snapshot chunks increment byte counters.

## Envelope v1

All integers are little-endian. The FNV1a-32 checksum covers the identity-bearing header fields plus the semantic payload and is only accidental-corruption detection, **not authentication**. Snapshot/chunk FNV hashes have the same limited role: deterministic corruption/content checks, not peer proof. Peer/node trust is established separately at the adapter boundary.

```text
+---------+------+-------+----------+---------+------+----------+-------------+----------+
| magic   | ver  | kind  | reserved | peer id | node | event seq| payload len | checksum |
| 4 bytes | u8   | u8    | u16=0    | u64     | u32  | u64      | u32         | FNV1a-32 |
+---------+------+-------+----------+---------+------+----------+-------------+----------+
| bounded semantic payload (world | learning | governance | interaction)                   |
+-------------------------------------------------------------------------------------------+
```

The DGF1 semantic kind tags are stable and additive:

| Tag | Semantic event |
|---:|---|
| 1 | world edit |
| 2 | learning event |
| 3 | governance result |
| 4 | semantic-entity interaction |

Identity is explicit at two levels:

- `NodeIdentity { peer: PeerId(u64), node: u32 }` identifies the producing federation node.
- `TransportEventId { origin, sequence }` is the idempotency/deduplication identity and reconnect order.
- A world `EditEvent` retains its existing `(node, sequence)` semantic ID. Its node must match the envelope node or decoding fails.
- Learning events add a bounded subject/player string at the transport boundary without changing the knowledge/gameplay contract.

## Bounds

| Item | Limit |
|---|---:|
| complete `DGF1` envelope | 4096 bytes |
| Linux `DGT1` socket-frame payload | 4096 bytes maximum |
| Linux `DGT1` socket-frame header | 10 bytes |
| Linux Unix-socket I/O timeout | caller-selected, >0 and <=30 seconds |
| actor ID | 64 UTF-8 bytes |
| learning/interaction subject | 64 UTF-8 bytes |
| interaction actor ID | 64 UTF-8 bytes |
| mastery graph nodes / edges | 16 / 32 maximum; current canonical graph is 8 / 7 |
| semantic entities | 4 maximum; canonical world defines exactly 2 |
| retained interaction audit events per learner | 64 |
| cell deltas per world event | 256 |
| receiver reorder buffer per origin | 64 events |
| sender reconnect event history | 256 events |
| retained cursor/lineage checkpoints | 1024 pairs |
| federated learners in one replica | 64 |
| retained learning audit events per learner | 64 |
| complete `DGS1` snapshot | 128 KiB |
| `DGC1` chunk payload | 1024 bytes |
| chunks per snapshot | 128 |
| zones | 64 |
| governance voters | 64 |
| governance proposals | 64 |
| retained governance audit events | 64 |
| advisory `DGPX` presence summary | 96 bytes |

World edit replay also rechecks current edit policy (`protected_margin`, protected/claimed zones, `public_build`, `max_edit_cells`) and rejects non-buildable remote materials before calling `World::apply_delta`. A syntactically valid packet therefore cannot bypass protected/claimed-cell policy merely by presenting matching before-state bytes.

## Cross-domain mastery and semantic-entity authority

The canonical mastery graph remains bounded and additive: the current shared checkout has exactly **8 nodes / 7 prerequisite edges**. Its evidence-bearing nodes are `pkc.identity-trust`, `pkc.authenticated-exchange`, `coding.reproducible-builds`, `urban.provenance-mark`, `rap.context-and-citation`, and the later campaign-owned `institutional.reasoned-authority`; the two synthesis nodes remain `synth.verifiable-publication` and `synth.contextual-trust`. The institutional node was added after the Phase-22 federation checkpoint without changing the federation transport bounds or any pre-existing node identity.

Exactly two semantic entities exist in the canonical world:

| Stable entity ID | Coordinate | Semantic transition |
|---|---:|---|
| `keeper.switchboard` | `(35,16)` | waiting -> authorized; completes `synth.verifiable-publication` |
| `console.provenance-relay` | `(18,10)` | dormant -> prepared -> attested; final transition completes `synth.contextual-trust` and consumes one trust-mark |

Learning and interaction cursors are intentionally separate per subject. `LearningEvent` advances the learning cursor and projects `MasteryState`; `InteractionEvent` advances the interaction cursor and atomically projects the relevant synthesis completion, semantic-entity state, and trust-mark authority. Neither cursor is inferred from terminal frames or from the other event class.

The interaction wire is fail-closed and bounded: subject/actor identity, entity/state/mastery-node tags, actor coordinates, monotonic sequence, transition shape, trust-mark preconditions, payload length, unknown tags, truncation, and trailing bytes are all validated before application. The canonical interaction sequence is three events, but the retained audit bound remains 64.

## Reorder, duplicate, loss, reconnect

Each origin has one monotonically increasing **transport** sequence across all semantic event kinds. This gives a single deterministic ordering between a realm's world, learning, governance, and interaction deltas while the projected learning and interaction cursors remain separate inside each learner.

```text
receive seq < cursor       -> duplicate, ignore idempotently
receive seq = cursor       -> apply, then drain contiguous buffered events
receive seq > cursor       -> bounded reorder buffer
buffer > 64                -> reject, no unbounded memory growth
reconnect                  -> request journal.replay_from(cursor)
cursor older than history  -> HistoryGap -> authenticated snapshot catch-up
```

A history gap is intentionally **not** repaired by guessing or last-write-wins. The receiver issues a `SnapshotRequest` containing its realm, origin, reconnect cursor, transport-lineage hash, and semantic-state fingerprint. The source verifies that cursor/hash against its separately bounded 1024-entry lineage checkpoint ring (cursor 1 is the fixed lineage seed), so event bytes may age out without erasing the receiver-prefix proof. A cursor older than both event history and the lineage checkpoint window still fails closed.

The source also requires the request realm to match its configured realm before it will mint a snapshot. Realm identity is therefore source-bound rather than copied blindly from caller-controlled request metadata.

Snapshot production is only exposed through a clean source `SnapshotReceiver`: its current semantic state must match the fingerprint maintained while it consumed its own journal stream. The target performs the same clean-state check before requesting or installing a snapshot. A local branch on either side therefore cannot be silently hidden inside catch-up.

## Snapshot and chunk catch-up

`DGS1` is a complete bounded semantic checkpoint, not a terminal or process image. Its identity binds:

- realm and producing `NodeIdentity`;
- receiver base cursor + base lineage hash + base semantic-state fingerprint;
- source next transport sequence + end lineage hash;
- exact world and governance revisions;
- mutable world tiles/rules/zones plus the deterministic local world schema;
- governance electorate/open proposal/vote state and a bounded 64-event audit tail;
- up to 64 learners, each with totals/mastery/learning cursor, deterministic review cards, projected mastery graph, projected semantic-entity state, a separate interaction cursor, and bounded learning/interaction audit tails.

DGS1/DGC1 keep outer framing version 1, while the current encoded semantic/world state schema is **version 4**. Schema 4 preserves the governance-history baseline introduced by schema 3 and packs the eight stable `MaterialId` tags into 4-bit nibbles (two world cells per byte). Raw-tile schemas 2/3 retain explicit decoder paths. At a trusted snapshot cursor the projected mastery graph, entity state, learning cursor, interaction cursor, resources, and trust-mark state are authoritative. A retained interaction log may be empty or a contiguous suffix ending at the projected interaction cursor; that suffix is audit evidence, **not a second replay authority**. Full replay consistency is required only when complete retained history is actually present. This prevents a bounded retained tail from contradicting or replacing the trusted projected state.

### Advisory presence (DGPX)

`PresenceSummary` provides a deliberately separate, bounded spectator/lobby signal: producing `NodeIdentity`, validated 1..=32-byte local session identity, player/observer role, global coordinate, typed district, and Grid Pulse phase. Its `DGPX` v1 encoding is capped at 96 bytes and validates magic/version, checksum, role/district/phase tags, identity syntax, exact length, and global-coordinate/district consistency.

Presence is **not** a DGF1 semantic kind. Decoding it cannot mutate `ReplicaState`, advance a semantic cursor, establish world position authority, or grant a realm capability. A future network presence service must still authenticate the transport peer and define bounded expiry; stale or spoofed presentation data must never become consensus state.

The full snapshot is capped at 128 KiB. `DGC1` splits it into at most 128 chunks. Each chunk explicitly carries version, realm, origin, complete-snapshot content hash, chunk index/count, total snapshot size, bounded payload length, and an accidental-corruption checksum. `SnapshotAssembler` accepts reordering and byte-identical duplicates, rejects conflicting duplicates or mixed snapshot identities, caps buffered memory at the snapshot limit, reports missing indexes for reconnect, and does not decode/install anything until all chunks and the complete content hash validate.

Snapshot install is atomic. Before replacing semantic state, `SnapshotReceiver` validates all of the following without mutation:

1. the adapter binding authenticates the same realm, local receiver node, and remote snapshot origin;
2. the receiver is not already halted on divergence;
3. its current semantic state still matches the fingerprint maintained by accepted transport replay;
4. snapshot base cursor, base lineage hash, and base state fingerprint exactly match the receiver request point;
5. world/governance revisions do not rewind;
6. no second origin has an active replay lineage that would make whole-state replacement ambiguous;
7. decoded world/governance/learning state satisfies all schema and memory bounds.

`SnapshotReceiver::install` repeats the complete bounded snapshot wire/state validation even when handed a directly constructed public `SnapshotImage`, so bypassing `SnapshotAssembler::finish` cannot bypass image invariants. Only after those checks do state, source cursor, source lineage hash, and source pending buffer change together. A halted divergent receiver is deliberately **not** repaired implicitly by ordinary snapshot install; reconciliation requires an explicit higher-level authority action.

## Authenticated transport boundary and realm capabilities

`AuthenticatedLoopbackAuthority` remains the deterministic adapter around the existing semantic byte contract. It enrolls a fixed set of `NodeIdentity` members in one `RealmId`, mints private-field `AuthenticatedPeerBinding`s for connected endpoint pairs, bounds each in-process queue, and rejects event or snapshot bytes whose claimed origin differs from the authenticated local endpoint. The receiving endpoint verifies the remote sender and realm again before delivering bytes to `SnapshotReceiver` or `SnapshotAssembler`.

On Linux, `federation::transport::unix` adds a real AF_UNIX transport without changing DGF1/DGS1/DGC1. Each endpoint is configured with a trusted policy that maps the expected remote `NodeIdentity` to an exact `UnixPeerCredentials { pid, uid, gid }` tuple. The adapter obtains the connected process credentials directly from Linux `SO_PEERCRED` and requires an exact match **before** constructing the private `AuthenticatedPeerBinding`. There is no self-asserted node/realm handshake field. Socket reachability, the filesystem pathname, source address, and FNV checksums are never accepted as peer proof. Deterministic same-process tests deliberately map multiple logical nodes to one OS process principal through endpoint-local trusted policy; an actual multi-process deployment must supply the corresponding explicit credential policy for each process, and a PID change requires that policy to be refreshed.

The Linux adapter wraps each already-bounded DGF1 or DGC1 payload in a transport-only `DGT1` frame: 4-byte magic, 1-byte version, 1-byte kind, and a 4-byte little-endian payload length. Payloads are limited to 4096 bytes and I/O uses a caller-selected nonzero timeout capped at 30 seconds. `TransportCounters.bytes_sent/bytes_received` count complete DGT1 wire bytes including that 10-byte header, while `semantic_event_bytes_sent` and `snapshot_chunk_bytes_sent` remain payload-only diagnostics and rendered-frame bytes remain zero. Malformed, truncated, unknown-kind, unsupported-version, and oversized framing is rejected before semantic mutation and poisons the connection closed. A listener refuses to replace an existing pathname, applies mode `0600` as defense in depth, and removes its pathname on teardown only when the inode/device still identify the socket it created. Those pathname controls reduce local accidents; they are not authentication.

Realm authorization remains explicit and bounded above transport identity. A realm has at most **64 members**, and each enrolled node has a fixed-size capability set for `world`, `learning`, `governance`, `interaction`, and `snapshot` service. `new_restricted` is default-deny; grants can be added or revoked by the realm authority. Existing `new` remains the compatibility constructor for the already-qualified fully trusted realm and starts enrolled members with all five capabilities.

Capability checks happen twice on both adapters: before a local endpoint queues/writes a semantic event or snapshot chunk and again after the remote endpoint has a complete bounded frame but before `SnapshotReceiver` or `SnapshotAssembler` mutation. Revocation therefore applies to already-open Unix connections and to frames already queued in-process or in-flight in the kernel. Capabilities never widen identity—a node with `world` authority still cannot send a packet claiming another node—and snapshot service is independent from ordinary semantic-event rights.

Linux `SO_PEERCRED` is an OS-authenticated **local process-principal** binding, not cryptographic remote-host authentication. Non-Linux builds expose no pseudo-authenticated fallback for this module, and a future TCP/Tor transport must use a cryptographic peer channel such as mutually authenticated TLS or Noise before it can mint the equivalent binding. Transport remains a bounded byte mover; semantic state, snapshot lineage, capability policy, and rendering authority stay elsewhere.

## Divergence policy

Replica application is transactional at the existing semantic boundaries. Any of these failures places the receiver into a halted divergence state:

- world revision mismatch or before-state mismatch;
- current protected/claimed/public-build policy rejects a cell;
- current world edit limit is exceeded;
- remote event attempts to place a non-buildable world-owned material;
- learning sequence or mastery precondition mismatch;
- review-schedule replay mismatch;
- interaction sequence/entity-state/mastery/trust precondition mismatch;
- governance revision/rule validation mismatch.

After divergence, later packets are rejected as `Halted`; ordinary snapshot catch-up also rejects the halted receiver. There is no silent merge and no last-write-wins path.

## Deterministic qualification

`tests/federation.rs` keeps the phase-1 `DeterministicLink` coverage:

- two-peer replay of world + learning + governance semantic events;
- three-peer convergence where one replica sees reorder, duplicate, loss, then reconnect catch-up;
- duplicate idempotency and reconnect cursor advancement;
- explicit local/remote world branch conflict causing a permanent halt;
- forged protected-zone delta rejection before world mutation;
- protocol version/checksum/unknown-origin rejection;
- bounded-history gap rejection;
- byte accounting that records semantic bytes and zero rendered-frame bytes.

`tests/federation_snapshot.rs` adds deterministic qualification for:

- two- and three-peer cold snapshot install followed by continued semantic delta replay;
- stale `HistoryGap` recovery after event bytes age out while the bounded lineage proof remains;
- snapshot chunk reorder, duplicate delivery, one lost chunk, missing-index recovery, and authenticated reconnect;
- malformed/corrupt chunks, wrong authenticated origin, wrong lineage, and local branch mutation with no partial state replacement;
- adapter rejection when a payload claims a different node from the authenticated endpoint;
- bandwidth accounting with snapshot and post-snapshot event bytes while rendered-frame bytes remain zero.

`tests/federation_mastery.rs`, `tests/federation_mastery_snapshot.rs`, and `tests/terminal_e2e.rs` bind the cross-domain layer to the same transport contract. The Phase 20/21 qualified seven-event path still produces DGF1 packet sizes `[86, 86, 86, 86, 91, 91, 91]` bytes (**617 total**), all below the historical **960-byte** one-district raw-cell floor (the connected realm contains 2880 cells), and the qualified post-snapshot semantic delta is **107 bytes** with rendered-frame transport bytes exactly **0**. Schema 4's compact world representation keeps the expanded current cold snapshot at **2257 bytes / 3 DGC1 chunks / 2413 chunk-wire bytes**. The terminal E2E reaches the Key Exchange Lab using public movement commands, completes the supported Public-Key Synthesis path, visits both semantic entities, performs all three interactions, verifies semantic terminal status, federates the resulting learning+interaction events to a clean receiver, installs the cold snapshot through authenticated loopback, and applies the post-snapshot delta without depending on ANSI/color output.

`tests/federation_presence.rs` qualifies the advisory path independently: bounded round-trip, checksum/oversize/identity/district mismatch rejection, and proof that DGPX bytes are rejected by `EventEnvelope` and have no `ReplicaState` mutation path.

`tests/federation_capabilities.rs` adds the authorization layer: restricted realms are default-deny, semantic kinds are independently scoped, revocation is live across already-open endpoints and queued frames, snapshot service has its own right, unknown members cannot be granted authority, and realm membership is capped at 64 without changing any DGF1/DGS1/DGC1 wire bytes.

`tests/federation_unix_transport.rs` qualifies the real Linux adapter with two/three-peer semantic delta delivery, stale `HistoryGap` recovery through DGS1/DGC1 and a torn-down/reconnected Unix connection, exact `SO_PEERCRED` policy mismatch rejection, wrong peer/node/realm rejection, semantic and snapshot capability revocation after a frame is already in flight, malformed/truncated/oversized-frame rejection without partial semantic or assembler mutation, pathname teardown/rebind cleanup, and transport counters whose aggregate byte totals include DGT1 framing while rendered-frame bytes remain zero. `DGT1` contributes a fixed 10-byte socket framing header per transmitted DGF1/DGC1 payload; it does not alter the qualified semantic wire bytes or snapshot contents.

The reusable delta contract remains `SemanticJournal -> Vec<u8> -> ReplicaReceiver`; snapshot recovery adds `SnapshotRequest -> DGS1 -> DGC1 -> SnapshotAssembler -> atomic install`. The loopback and Linux AF_UNIX adapters now prove the same binding/capability seam through deterministic and real kernel transport respectively. A non-local TCP/Tor adapter remains a later transport implementation and must add cryptographic peer authentication without weakening these semantic, snapshot, or capability boundaries.
