# R4 authenticated epoch-lineage spoof and remount oracle

**Identity:** `DG-SV-R4-EPOCH-LINEAGE-FU-20261121-D`; parent `DIALECTIC-GRID-R4-EPOCH-PROJECTION-20261121-20261121-D373F6`; dispatched OCP `DIALECTIC-GRID-20261121-R4-EPOCH-LINEAGE-SPOOF-20261121-AEA8C0`. Baseline `25b4265`; read-only comparison `agent/dg-scene-view-oracle-20261120`. **Status: specification/falsification only, runtime UNKNOWN.**

## Observed contract versus absent authentication

The comparison contract is explicitly a proposed fixture oracle, not a Rust export/wire format/browser adapter (comparison `docs/architecture/scene-view-v1-contract.md:1-9,40-44,53`). Its producer-local `render_tick` is separate from gameplay/world/governance time (`:28`); the delta text demands installed base and **strict greater** `tick > base` (`:34`), with missing ticks requiring a coherent snapshot (`:36`). The fixture code instead checks **exactly +1** using `checked_add(1)` (`tests/scene_view_contract.rs:214-230`); it clones, validates before-material/sorted cells, and commits on success (`:232-259`). Fixture tests at `:269-289,315-344` cover test-local parsing/determinism/atomicity, not epochs, subscriptions, browser DOM or remounts. `fixtures/scene-view-v1/missing-delta.scene:1-6` rejects base 12 → 15. Exact +1 is a provisional conservative oracle policy; cumulative skipped ticks remain unresolved contract semantics, never implied acceptable by strict-greater alone.

Parent `docs/reviews/scene-view-r4-epoch-projection-fu-20261121.md:7-12,36-40` specifies g/s/e/q fencing and admits missing runtime lineage verification. The asset parent `docs/reviews/scene-view-r4-asset-projection-fu.md:18-24,37,47-63` likewise specifies a state model but no implemented authenticator. **UNKNOWN:** authenticated producer epoch issuance, binding of subscription s to epoch e, identity of producer instance, handshake nonce/signature/channel authority, replay protection, teardown acknowledgment, and whether any transport authenticates B. A claimed `epoch=B` string or a tick reset to zero proves nothing.

## Minimal safe model / observables

`K=(g,mountLive,s,subscriptionProof,e,epochProof,q,phase,P,rafToken)`. Proof here means externally verified lineage from a trusted subscription-establishment interface; it is **not** a caller-supplied `epoch` field. On teardown increment g and invalidate s/proof **before** invoking any callback-capable unsubscribe; late messages cannot acquire fresh lineage by substituting B in their payload. A new g2/s2 must not accept data until its own proof is established. If no authenticated establishment mechanism exists, fail closed: `AwaitAuthenticatedSnapshot`, never promote B.

`P` is an immutable `(canonicalSceneBytes,canonicalSemanticDOMBytes,e,t,w,r,overlays)` object, committed atomically after complete validation. Define independent SHA-256 fingerprints `HS=SHA256(canonicalSceneBytes)`, `HD=SHA256(canonicalSemanticDOMBytes)` and combined `HP=SHA256(lengthPrefix(scene)||scene||lengthPrefix(DOM))`. Store baseline named `P_A20=(A20,DA20,A,t20,w2,r1)`, and properly authenticated new `P_B0=(B0,DB0,B,t0,w0,r0)`, with `HS_A20,HD_A20,HP_A20` and `HS_B0,HD_B0,HP_B0` calculated from fixtures at test setup, not invented literal hex. The epoch/proof metadata must be included in integrity assertions separately even if projection serialization excludes transport provenance. Rejected events demand bit-for-bit equality for both immutable byte arrays, all three hashes, installed tuple, and semantic DOM node serialization; no repaint/RAF/snapshot request unless the event is a legitimate recovery transition.

Use deterministic FIFO scheduler with explicit microtask/callback tie injection and event counter ≤1000/run. Log `(event,originSubscription,verifiedOrigin,claimedEpoch,claimedTick,g,s,q,phase,HS,HD,HP,authorityCalls,snapshotCalls,rafCalls)`. Every table row runs in listed order and with the named tied pair reversed; only *lawful pre-fence* work may differ in side-effect counts.

## Deterministic adversarial schedules

All rows begin `g1/s1` with independently verified `A:t20` unless they describe the handshake. `T` is `teardown(g1)` then `mount(g2)`, newly established `s2`; `B0` is a **verified s2-bound** coherent snapshot. `Z` means unchanged scene+DOM byte arrays and digests, tick/epoch/proofs, zero authority calls, zero unauthorized RAF, no installed callback. Unless noted, force stale deliveries directly into the consumer callback (do not rely on an unsubscribe preventing them).

| ID | Schedule (including reverse tie) | Required result / control |
|---|---|---|
| L01 | `T → verified(s2,B) → B0 → stale delta(s1,A,20→21)`; reverse `B0 ↔ stale` | Install B0 once; s1 delta Z regardless of arrival. Before B0, stale s1 also Z. |
| L02 | `T → verified(s2,B) → B0 → stale full snapshot(s1,A,t99)`; reverse snapshot ↔ B0 | s1 snapshot Z even if numeric tick 99 exceeds B0; no reset to A. |
| L03 | `T → verified(s2,B) → B0 → spoof(s1,claimed B,t1,base B0)`; reverse spoof ↔ B0 | Reject despite apparently contiguous B0→1; provenance s1 does not gain s2 authority. |
| L04 | `T → unverified(s2,claimed B) → purported B0`; reverse unverified token ↔ purported snapshot | Do not install B0: all scene+DOM bytes remain last safe P_A20 or explicitly blank presentation; `AwaitAuthenticatedSnapshot`. UNKNOWN handshake must not be silently synthesized. |
| L05 | `T → verified(s2,B) → B0 → valid(s2,B,0→1)`; reverse valid ↔ B0 | Positive: after B0, one atomic B1/DB1 install; before B0, delta must be rejected or buffered without installation and only retried under explicit policy. |
| L06 | `T → verified(s2,B) → B0 → duplicate(s2,B,t0) → stale(s1,A,t20)`; reverse duplicate ↔ stale | Duplicate never overwrites B0 or mutates DOM, no fabricated tick; stale s1 Z. |
| L07 | `T → verified(s2,B) → B0 → forged(s2,claimed A,t21) → valid(s2,B,0→1)`; reverse forged ↔ valid | If actual s2 lineage is B, claimed A rejected, valid B1 only; rejection must not let forged payload poison s2 proof. |
| L08 | `teardown callback synchronously emits s1 snapshot claimed B:t0 → mount(g2)/s2 → verified B0`; reverse teardown emission ↔ invalidation fence | Invalidate before unsubscribe; callback Z; legitimate B0 installs only after s2 authentication. |
| L09 | `begin async validate(s1,A,20→21) → T → verified B0 → resume validator`; reverse validator resolve ↔ teardown | Commit fence checks original g/s/e/proof and installed P identity; old validator Z when late; pre-teardown commit may be lawful A21 but must not leak into B0. |
| L10 | `T → verified(s2,B) → B0 → delayed s1 A:t0 (same numeric tick) → s2 B:t0 duplicate`; reverse delayed ↔ duplicate | Epoch/tick ABA cannot equate A0 and B0; both callbacks Z after B0, distinct epoch-aware identity. |
| L11 | `T → verified(s2,B) → B0 → forged(s1,B,base0→2) gap → valid(s2,B,0→1)`; reverse forged ↔ valid | Wrong subscription gap cannot set `resyncPending`, request snapshots or block lawful s2 delta; valid B1 only. |
| L12 | `T → verified(s2,B) → B0 → s2 B0→1 with invalid cell/material or DOM serializer throw → coherent s2 B snapshot2`; reverse failure ↔ snapshot | Failed transaction preserves B0 scene/DOM/digests, asks at most one authenticated resync; valid current snapshot2 replaces both atomically, never mixed B scene with old DOM. |

Further negative controls: duplicate or revoked subscription proof, stale q from g1, reentrant snapshot response before q is recorded, B epoch claim replayed from s1, same B tick with changed payload, overflow `u64::MAX→0`, invalid base rules/world and unsubscribe emitting nested callbacks. Positive controls: verified A20→21 prior teardown; verified B0→1 after remount; verified matching-q B snapshot. Every rejected injection should be retried with genuine s2 lineage as a **positive** comparator if its content otherwise satisfies schema/ordering.

## Throwing authority spy and bytes

Install fail-on-call, increment-before-throw spies on gameplay command entrypoints, movement/collision decisions, `World` edit and revision mutators, governance/federation command and vote mutations, and `ExplorationState::tick`. A Scene View event path must generate `authorityCalls=0`, including malformed/spoofed payloads and rejected snapshots. Before *each injected event*, deep-freeze/copy `sceneBytes`, `DOMBytes`, and authoritative world/game/exploration/rules bytes; verify latter unchanged even on accepted presentation updates. Throwing spies must fail the test, not be swallowed as normal malformed-frame handling. Record graphics side effects separately. The candidate `Scene` (`tests/scene_view_contract.rs:203-211`) has no s/e/g/q/DOM, so this cannot be asserted by the existing Rust fixture test.

## Evidence, status, and independent follow-ups

Host-only static inspection: `git show agent/dg-scene-view-oracle-20261120:docs/architecture/scene-view-v1-contract.md`; `git show ...:tests/scene_view_contract.rs`; `git show ...:fixtures/scene-view-v1/missing-delta.scene`; `rg -n` against both parent reviews. Current checkout lacks comparison branch contract and fixture at current paths; branch-qualified `git show` is required. No browser/GPU/npm/network Git, live provider, hardware, production modification or runtime test. Twelve schedules **specified**, not run; authentication proof remains **UNKNOWN**, R4 **not accepted**.

Three non-overlapping follow-up work fields (prompt bodies are also supplied as structured checkpoint follow-ups; operator delivery must be verified independently):

1. **Lineage transport attestation oracle:** own a unique test-only `-lineage-attestation` report and fixture; identify exact production subscribe/auth proof if present or output UNKNOWN; inject s1→B spoof, revoked proof, teardown reentrancy and B0 legitimate control; no production edits; hash scene+DOM.
2. **Async callback/commit fence oracle:** own unique `-lineage-race` test/report; deterministic barriers before validation/commit, reverse fence/delta/snapshot ties, q reentry, exactly-once cancellation; prove old g/s/e cannot commit; no production edits.
3. **DOM/authority replay oracle:** own unique `-lineage-dom-authority` test/report; canonical serialized DOM plus scene byte fingerprints at each event; throwing authority spies and B0→B1 control; verify bad payloads cannot trigger gameplay; no production edits.

The operator must copy the exact mandatory recursive delegation contract and campaign rule supplied in the parent OCP prompt into **every** dispatched child; child prompt IDs/tasks must remain unique. Dispatch receipt is not implementation verification; inspect final artifacts/tests/checkpoints and issue corrective follow-ups. Hardware boundaries stay host-only.
