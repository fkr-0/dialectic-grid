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

1. Stable `PeerId` + `NodeIdentity` origins and monotonic `TransportEventId`s in a dependency-free versioned `DGF1` binary envelope.
2. One bounded semantic journal per origin with reconnect cursors, 256-event retained history, explicit `HistoryGap` failure, and no guessed state repair.
3. Idempotent duplicate rejection plus a bounded 64-event reorder buffer; contiguous pending events drain only after the missing sequence arrives.
4. Explicit fail-closed divergence: world revision/precondition mismatches halt the replica, and remote world deltas recheck protected/claimed/public-build policy before mutation. There is no last-write-wins path.
5. Compact world, `LearningEvent`, and `GovernanceEvent` payloads with deterministic two/three-peer loss/reorder/duplicate/reconnect tests and semantic bandwidth counters. Representative packets are 99/86/94 bytes (279 total) versus a 960-byte one-byte-per-cell frame floor; rendered-frame bytes stay zero.
6. Rendering remains entirely client-side; transport has no renderer/theme/frame dependency.
7. `DGS1` bounded semantic snapshots bind realm/node, receiver base cursor/lineage/state fingerprint, source transport cursor/lineage, world/rules/zones, governance state, and bounded learning/review replay state; complete images are capped at 128 KiB.
8. `DGC1` chunks explicitly identify realm/origin/snapshot hash/index/count/total-size, use 1024-byte payloads with at most 128 chunks, support bounded reorder/duplicate/missing-index reconnect, and install only after complete validation.
9. Journals retain a separate bounded 1024-entry cursor/lineage checkpoint ring so stale `HistoryGap` recovery can still prove its prefix after event bytes have aged out; older unprovable cursors fail closed.
10. `AuthenticatedLoopbackAuthority` enrolls realm members and mints capability-bound peer/node endpoints around the byte contract. Claimed event/snapshot origins are checked against the authenticated endpoint before delivery; FNV remains corruption detection only.
11. Snapshot production and install both reject semantic state mutated outside accepted transport replay. Install also rejects halted divergence, semantic rewind, wrong realm/node/binding, base cursor/lineage mismatch, and ambiguous multi-origin whole-state replacement without partial mutation.
12. Deterministic qualification covers two/three-peer cold snapshots, stale-gap recovery, reordered/duplicated/lost chunks plus reconnect, post-snapshot deltas, malformed/wrong-origin/wrong-lineage rejection, and snapshot/delta bandwidth with rendered-frame bytes fixed at zero.
13. Cross-domain federation keeps DGF1 tags `world=1`, `learning=2`, `governance=3`, `interaction=4`; schema-2 snapshot state carries authoritative projected mastery/entity state plus separate learning/interaction cursors and bounded audit tails. The qualified 4-learning + 3-interaction DGF1 path remains 617 semantic bytes, the post-snapshot delta remains 99 bytes, and rendered-frame transport stays zero. The Phase-22 pre-institutional-receipt snapshot baseline was 2703 bytes in 3 / 2859 chunk-wire bytes; the current shared checkout after campaign commit `09f8813` measures 2716 bytes in 3 / 2872 chunk-wire bytes because the canonical mastery graph additively grew from 7/5 to 8/7.
14. Realm authorization is explicit above transport identity: at most 64 enrolled nodes, fixed-size independent `world`/`learning`/`governance`/`interaction`/`snapshot` capabilities, a default-deny restricted constructor, bounded grants/revocation, and send+receive enforcement so revocation applies even to already-open channels and queued frames without changing semantic wire formats.
15. Linux has a real AF_UNIX adapter around that same byte/capability boundary. It requires an exact configured `NodeIdentity -> {pid,uid,gid}` policy to match kernel `SO_PEERCRED` before minting an authenticated binding, uses bounded 10-byte `DGT1` length framing with <=4096-byte payloads and <=30-second I/O timeouts, rechecks live capabilities before write and before semantic/assembler mutation, rejects malformed/truncated/oversized or wrong identity/realm traffic fail-closed, and safely tears down/rebinds its socket path. Pathnames, reachability, self-asserted fields, and FNV are never peer authentication.

Next federation stages:

1. Add a cryptographically authenticated non-local TCP/Tor adapter (or an explicitly portable local-authentication seam) without weakening the qualified Linux `SO_PEERCRED`, semantic-receiver, snapshot-lineage, or capability boundaries.
2. Add presence summaries without making presence or terminal presentation consensus authority.
3. Record the governance-rule revision that authorized each later world edit so replay can explain historical validity across rule changes.
4. Define an explicit operator-governed reconciliation/reset ceremony for already-halted divergent replicas; ordinary snapshot catch-up must remain unable to erase divergence silently.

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

## Governance playground — first runnable slice implemented

Players can already experiment with consensus on meaningful world rules:

- proposals snapshot the eligible player electorate and the selected tally mechanism;
- duplicate/ineligible votes, bad bounds, missing quorum, and stale result replay fail closed;
- simple-majority and supermajority mechanisms are implemented separately from rule application;
- accepted results emit revisioned `GovernanceEvent`s suitable for later federation replay;
- `max_edit_cells`, `max_fill_cells`, `protected_margin`, and `public_build` are bounded governable targets;
- terminal `propose`, `vote`, `resolve`, and `proposals` commands make the loop playable now;
- acceptance tests prove a player vote changes `max_edit_cells`, making a previously valid 2D construction fail, then a later vote raises the limit and the same construction succeeds.

Next governance experiments:

1. Bind electorate membership to multiplayer/federated player identity and realm capability grants rather than the current local starter electorate.
2. Add claim/zoning proposals, material availability, district-development choices, and time-bounded construction permissions.
3. Add approval, ranked-choice, liquid/delegated, quadratic, and constitutional/supermajority experiment modules while freezing the chosen mechanism per proposal.
4. Record the governance-rule revision that authorized every later build event so federation replay can explain why an edit was valid when created.
5. Add cross-realm proposal authority and explicit local-vs-federated decision scopes, plus counterfactual replay/metrics for comparing mechanisms.

## Terminal UX follow-up

The current line protocol is intentionally safe and dependency-free. A later phase can add a raw-key TUI behind a small terminal crate while preserving the same `Game`, `World`, command, and renderer boundaries. Raw-key input is a presentation concern; it must not become the world-state or networking model.
