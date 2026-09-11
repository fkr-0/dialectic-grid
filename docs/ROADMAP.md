# Dialectic Grid roadmap

## Phase 0.1.0: playable local world — implemented

- Real 2D world model, collision, starter district, ANSI terminal renderer.
- Line-oriented terminal control loop with movement and builder mode.
- Stable material/domain identifiers and data-driven material unlock metadata.
- Deterministic bounded single-cell, line, rectangle, flood-fill, and stamp edits.
- Atomic edit validation, protected/claimed zone seam, revisioned semantic deltas.
- Strict replica delta replay and focused tests for collision, validity, determinism, revisions, and replay.

## Federation transport — semantic replay + trusted snapshot catch-up + authenticated local socket implemented

Goal: replicate semantic world/learning/governance/interaction events instead of terminal frames.

Implemented now:

1. Stable `PeerId` + `NodeIdentity` origins and monotonic `TransportEventId`s in a dependency-free versioned `DGF1` binary envelope. DGF1 v2 keeps the existing semantic kind tags and adds an explicit governance-authorization revision to world events; v1 remains explicitly decodable for compatibility but legacy world events have no replay authority without that provenance.
2. One bounded semantic journal per origin with reconnect cursors, 256-event retained history, explicit `HistoryGap` failure, and no guessed state repair.
3. Idempotent duplicate rejection plus a bounded 64-event reorder buffer; contiguous pending events drain only after the missing sequence arrives.
4. Explicit fail-closed divergence: world revision/precondition mismatches halt the replica, and remote world deltas recheck protected/claimed/public-build policy before mutation. Every new world edit records the distinct governance revision that authorized it; replay requires that revision at the same semantic-history position, reconstructs that historical rule deck from governance evidence, and rejects missing, stale, forged, unavailable, or contradictory provenance before mutation. World revision, governance revision, and transport sequence remain separate authorities. There is no last-write-wins path.
5. Compact world, `LearningEvent`, and `GovernanceEvent` payloads with deterministic two/three-peer loss/reorder/duplicate/reconnect tests and semantic bandwidth counters. Representative DGF1 v2 packets are 107/86/94 bytes (287 total) versus a 960-byte one-byte-per-cell frame floor; rendered-frame bytes stay zero.
6. Rendering remains entirely client-side; transport has no renderer/theme/frame dependency.
7. `DGS1` bounded semantic snapshots bind realm/node, receiver base cursor/lineage/state fingerprint, source transport cursor/lineage, world/rules/zones, governance state, and bounded learning/review replay state; complete images are capped at 128 KiB. World snapshot schema 4 retains schema-3 governance-history authority while nibble-packing the eight stable material IDs two cells per byte. Raw-tile schemas 2/3 retain explicit decoder paths; schema 2 is accepted only when its retained history is complete enough to reconstruct authority from deterministic genesis.
8. `DGC1` chunks explicitly identify realm/origin/snapshot hash/index/count/total-size, use 1024-byte payloads with at most 128 chunks, support bounded reorder/duplicate/missing-index reconnect, and install only after complete validation.
9. Journals retain a separate bounded 1024-entry cursor/lineage checkpoint ring so stale `HistoryGap` recovery can still prove its prefix after event bytes have aged out; older unprovable cursors fail closed.
10. `AuthenticatedLoopbackAuthority` enrolls realm members and mints capability-bound peer/node endpoints around the byte contract. Claimed event/snapshot origins are checked against the authenticated endpoint before delivery; FNV remains corruption detection only.
11. Snapshot production and install both reject semantic state mutated outside accepted transport replay. Install also rejects halted divergence, semantic rewind, wrong realm/node/binding, base cursor/lineage mismatch, and ambiguous multi-origin whole-state replacement without partial mutation.
12. Deterministic qualification covers two/three-peer cold snapshots, stale-gap recovery, reordered/duplicated/lost chunks plus reconnect, post-snapshot deltas, malformed/wrong-origin/wrong-lineage rejection, and snapshot/delta bandwidth with rendered-frame bytes fixed at zero.
13. Cross-domain federation keeps DGF1 tags `world=1`, `learning=2`, `governance=3`, `interaction=4`; schema-4 snapshot state carries authoritative projected mastery/entity state plus separate learning/interaction cursors, bounded audit tails, the governance-history rule baseline used for edit provenance, and compact 4-bit material cells. The qualified 4-learning + 3-interaction DGF1 path remains 617 semantic bytes, the DGF1 v2 post-snapshot world delta is 107 bytes, and rendered-frame transport stays zero. Despite expanding the realm from 960 to 2880 cells, current qualification is 2257 snapshot bytes in 3 / 2413 chunk-wire bytes in `tests/terminal_e2e.rs`.
14. Realm authorization is explicit above transport identity: at most 64 enrolled nodes, fixed-size independent `world`/`learning`/`governance`/`interaction`/`snapshot` capabilities, a default-deny restricted constructor, bounded grants/revocation, and send+receive enforcement so revocation applies even to already-open channels and queued frames without changing semantic wire formats.
15. Linux has a real AF_UNIX adapter around that same byte/capability boundary. It requires an exact configured `NodeIdentity -> {pid,uid,gid}` policy to match kernel `SO_PEERCRED` before minting an authenticated binding, uses bounded 10-byte `DGT1` length framing with <=4096-byte payloads and <=30-second I/O timeouts, rechecks live capabilities before write and before semantic/assembler mutation, rejects malformed/truncated/oversized or wrong identity/realm traffic fail-closed, and safely tears down/rebinds its socket path. Pathnames, reachability, self-asserted fields, and FNV are never peer authentication.
16. `DGPX` presence summaries are a separate <=96-byte advisory wire for node/session identity, role, global coordinate/district, and Grid Pulse phase. Strict decoding validates checksum, identity bounds, enum tags, and coordinate/district consistency. Presence is intentionally not a DGF1 semantic kind, has no `ReplicaState` application path, and grants no capability.

Next federation stages:

1. Add a cryptographically authenticated non-local TCP/Tor adapter (or an explicitly portable local-authentication seam) without weakening the qualified Linux `SO_PEERCRED`, semantic-receiver, snapshot-lineage, or capability boundaries.
2. Add authenticated transport publication/subscription and bounded expiry for advisory `DGPX` presence without promoting it to consensus authority.
3. Define an explicit operator-governed reconciliation/reset ceremony for already-halted divergent replicas; ordinary snapshot catch-up must remain unable to erase divergence silently.

## Knowledge progression — public-key playable slice implemented

Goal: make knowledge acquisition the actual resource/progression engine.

The public-key branch now has a complete first playable learning loop:

- four-stage deterministic RSA and ElGamal quests with toy-sized arithmetic and defensive failure analysis;
- partial-credit scoring, explicit confidence, monotonic mastery, XP, insight, cipher-parts, reputation, and trust-mark rewards;
- compact semantic `LearningEvent` deltas rather than terminal-frame state;
- a mastery-gated `cipher-glass` material and consumable `trust-sigil` world stamp;
- cross-domain synthesis joining coding + graffiti provenance with signatures/fingerprints/trust/hybrid encryption;
- curriculum coverage for modular arithmetic/primes/groups/inverses/exponentiation, key roles/threat models, RSA padding/textbook hazards, ElGamal randomness/nonce reuse, signatures/key distribution, authenticated exchange, forward-secrecy distinctions, and hybrid encryption.
- spatial activation at the Key Exchange Lab (`K`), with a deterministic `interact` seam rather than globally startable crypto quests;
- a four-stage general public-key synthesis node covering signatures/fingerprints/key distribution/trust, authenticated exchange, forward-secrecy boundaries, and hybrid asymmetric/symmetric design;
- bounded deterministic spaced-repetition scheduling derived only from semantic `LearningEvent` integers and event sequence, with exact replay and duplicate/out-of-order rejection;
- a canonical bounded 7-node / 5-edge mastery graph spanning public-key cryptography, coding, urban provenance, and 1990s-rap context, with two synthesis nodes projected from semantic evidence;
- exactly two stable semantic entities, `keeper.switchboard` at `(35,16)` and `console.provenance-relay` at `(18,10)`, whose three total transitions project synthesis/entity/trust state through a separate interaction cursor.

Phase 21 hardens that completed model rather than expanding it: `tests/terminal_e2e.rs` walks a fresh player through public movement commands, the supported Public-Key Synthesis route, both entities and all three interactions, verifies semantic terminal output without ANSI/color dependence, federates the resulting seven semantic events to a clean receiver, then validates authenticated cold snapshot install plus one post-snapshot delta.

Next knowledge stages:

1. Add equivalent challenge packs for absurdism/existentialism, CS/coding, urban art/graffiti, drawing/composition, 1990s rap, blaxploitation, hardboiled literature, and classic SF without changing the qualified canonical graph implicitly.
2. Make more material/tool recipes consume knowledge-earned resources and combine multiple domain mastery requirements rather than hard-coded starter unlocks.
3. Add cooperative cross-domain quests so synthesis beats trivia memorization, including trust/identity debates that connect public-key cryptography with philosophy.
4. Keep challenge presentation text separate from authoritative scoring/rules so federated hosts can exchange packs without making UI prose consensus-critical.

## Exploration loop and local session roles — implemented

Goal: make movement through Cypher Yard produce a reason to explore without corrupting the established campaign/knowledge economy.

- `Grid Pulse` is deterministic action-sequence ambience: successful player movement and accepted builds advance a bounded four-phase cycle (`blue-hour`, `open-stacks`, `prime-cypher`, `after-hours`), while rejected actions and observer viewpoint movement do not.
- The nine existing domain landmarks form an `Archive Circuit`. First visits record one fragment; 3/6/9-site milestones award exploration-local street-cred.
- `visit` is additive world interaction for landmark lore and phase-aware events. Bare `interact` retains its established Key Exchange Lab meaning for protocol compatibility.
- Breakbeat Commons runs one claimable cypher session per Grid Pulse cycle during `prime-cypher`, rewarding local cypher-tokens/street-cred rather than campaign XP/resources.
- `Game::starter_session` validates a bounded local identity and binds it to the starter governance electorate. `SessionRole::Observer` can move a read-only viewpoint but mutation commands fail closed before semantic authority executes.
- Renderer instrumentation exposes role, identity, pulse, and fragment progress without making the terminal frame authoritative state.
- One authoritative 144x20 realm now contains typed `CypherYard`, `ArchiveAnnex`, and `SignalVault` districts at stable global x ranges. The terminal keeps a district-scale 48-cell viewport rather than inventing renderer-local coordinates.
- Archive Annex and Signal Vault terrain is generated deterministically from fixed integer seeds with guaranteed traversal lanes. Stable `!` caches provide two bounded one-shot signal shards; `visit` at the world-owned `=` gate spends both to unlock Signal Vault; the `?` terminal indexes lore and can spend one local field-note to repair signal integrity.
- Five stable `^` district hazards make Grid Pulse mechanically relevant without wall-clock RNG: Archive Static is active during blue-hour/after-hours and Signal Feedback during prime-cypher/after-hours. Active contacts drain bounded signal integrity; exhaustion reroutes deterministically to the district entrance. `~` study-mat and `:` neon-grid cells restore integrity, so governed terrain edits can shape safer routes without moving or overwriting world-owned hazard identity.
- `districts` and contextual `tutorial` commands expose route state through the existing command protocol. First district entries and cache/gate actions are local deterministic exploration state; observer movement remains viewpoint-only and cannot claim/unlock/advance it.
- `hazards`, `pulse`, and `inventory` expose pressure/integrity state through the existing command path. Command-journal save/load replays district position/progression/hazard state deterministically, and meaningful district/cache/gate/hazard events reuse the terminal bell event seam.
- Bounded realm-seeded content scheduling is now live: one safe-spine `&` encounter per district/cycle rotates among Cipher Courier, Stack Curator, and Frequency Ghost from deterministic integer mixing. `encounters` is observer-safe; player claims are once-per-district-cycle, capped at six local field-notes, and the Afterimage Terminal consumes notes for deterministic hazard repair. Claimed contacts leave the renderer until the next cycle.

Next exploration/world stages:

1. Decide which exploration state, if any, becomes federated semantic authority before putting fragments/tokens/shards/field-notes on DGF1. Local-only state must remain explicitly local until that contract exists.
2. Extend persistence so campaign, world, exploration, and player session state have one versioned recovery story with atomic writes and explicit migration/rejection behavior rather than command-journal replay alone.
3. Expand the now-qualified hazard seam with authored alternate routes and optional cooperative mitigation only after deciding whether any mitigation resource is local or federated authority.
4. Add more encounter archetypes/content packs only behind the existing deterministic schedule contract; authored traversal lanes and replay identity remain non-negotiable.

## Governance playground — first runnable slice implemented

Players can already experiment with consensus on meaningful world rules:

- proposals snapshot the eligible player electorate and the selected tally mechanism;
- duplicate/ineligible votes, bad bounds, missing quorum, and stale result replay fail closed;
- simple-majority and supermajority mechanisms are implemented separately from rule application;
- accepted results emit revisioned `GovernanceEvent`s suitable for later federation replay;
- `max_edit_cells`, `max_fill_cells`, `protected_margin`, and `public_build` are bounded governable targets;
- terminal `propose`, `vote`, `resolve`, and `proposals` commands make the loop playable now;
- acceptance tests prove a player vote changes `max_edit_cells`, making a previously valid 2D construction fail, then a later vote raises the limit and the same construction succeeds;
- accepted world edits record their authorizing governance revision, retained governance history reconstructs the exact historical rule deck, and federation tests prove an edit remains explainable after later rule changes while stale/mismatched revision claims fail atomically.

Next governance experiments:

1. Bind electorate membership to multiplayer/federated player identity and realm capability grants rather than the current local starter electorate.
2. Add claim/zoning proposals, material availability, district-development choices, and time-bounded construction permissions.
3. Add approval, ranked-choice, liquid/delegated, quadratic, and constitutional/supermajority experiment modules while freezing the chosen mechanism per proposal.
4. Add cross-realm proposal authority and explicit local-vs-federated decision scopes, plus counterfactual replay/metrics for comparing mechanisms.

## Terminal UX follow-up

Immediate raw-key play is implemented with `crossterm` while the line protocol remains intact. Contextual `tutorial` hints, district/status instrumentation, meaningful terminal-bell cues, and save/load replay are now present. Next UX work should add bounded observer/presence overlays and clearer interactive save/load affordances while keeping all presentation/session concerns outside world-state and networking authority.
