# Scene View R10 — subscription replacement and synchronous unsubscribe

OCP: `DIALECTIC-GRID-DG-SV-GENERATION-R10-20261120-20261120-72E5D4`  
Unique follow-up: `DG-SV-GENERATION-R10-20261120-644377`  
Parent: `DIALECTIC-GRID-20261120-SCENE-TEARDOWN-GENERATION-REENTRANCY-20261120-644377`  
Scope: HOST-only independent falsification specification. **Not an executed R10 test and not proof of an implementation.** Candidate branch `agent/dg-scene-view-oracle-20261120` was inspected read-only.

## Evidence (verified against exact git-show line numbers)

- `git show agent/dg-scene-view-oracle-20261120:docs/architecture/scene-view-v1-contract.md | nl -ba`, lines **3, 7–13**: contract/fixture proposal, explicitly no production export, no inspected snapshot/delta producer, and no implemented Rust schema.
- Same command, lines **26–28**: independent world/rules revisions and producer-local presentation tick; these are **not** subscription identity.
- Same command, lines **34–36**: exact delta base, monotonic ticks, atomic validation, gap-triggered resync. The text's `render_tick > base_render_tick` conflicts with fixture's contiguous `+1` rule.
- Same command, lines **42–44**: non-authoritative read-only consumers; required cancellation and disposal for unmount/suspension, but no specified replacement subscription ownership or reentrant unsubscribe ordering.
- `git show agent/dg-scene-view-oracle-20261120:tests/scene_view_contract.rs | nl -ba | sed -n '205,295p'`, lines **214–231**: synchronous fixture delta validation with exact triple base and checked `+1` tick; **232–259**: staged atomic install; **269–289**: fixture determinism only. None schedules callbacks, subscribes, reconnects, or invokes unsubscribe.
- `git ls-tree -r --name-only agent/dg-scene-view-oracle-20261120 | rg 'scene.view|scene_view'` lists contract, fixtures and test but no scene-view production module. Absence of an R10 implementation is the supported conclusion for this examined candidate, not a claim about all possible external adapters.
- Prior specifications: `docs/reviews/scene-view-teardown-generation-check.md` (R10 and reentrancy), `scene-view-teardown-races-followup.md` (queued callbacks survive cancel), `scene-view-lifecycle-ticks.md` (tick/epoch caveat).

## Required ownership and acceptance model

Model state as `mountGeneration=g1`, `activeSubscription=(s1, epoch A)`, `phase=Live`, immutable installed projection `P=(A,12,w2,r1)`, and a single outstanding snapshot request owned by that subscription. Reconnect **does not increment g1**. Subscription handles are opaque unique identities, never reused for the lifetime of the mount, including if the transport reconnects to the same producer epoch. Epoch is the producer's continuity lineage, not a replacement for subscription identity; `s2` may legitimately advertise **the same epoch A** as `s1`. A producer restart/replay must instead use a distinct epoch, with a coherent snapshot.

Before invoking any foreign `unsubscribe(s1)`, atomically:
1. Retire `s1` from accepted subscription ownership and outstanding-request ownership; mark its release attempt as consumed and remove it from the owned set.
2. Set `activeSubscription=s2` (or a replacement-pending state bound uniquely to s2) and `phase=AwaitSnapshot`; keep `mountGeneration=g1`.
3. Prohibit delta installation while AwaitSnapshot, including s2 deltas before s2's coherent snapshot. The new s2 snapshot must pass mount, subscription, epoch, schema and coherence checks before its one atomic installation.
4. Only then invoke `unsubscribe(s1)`; it may synchronously call s1's callback and recursively request reconnect/unmount. No retired callback can mutate `projection`, `phase`, `activeSubscription`, tick/revision counters, request bookkeeping, DOM, graphics, or authority, or schedule work. Use the guard **before parsing and before any observable effect**.
5. Following every reentrant/external call, recheck captured mount, subscription and epoch immediately before commit/scheduling. An entry guard alone is insufficient when an initially current callback triggers a replacement midway through execution.

If subscribing to s2 can synchronously invoke its callback, install the s2 token/awaiting state before calling `subscribe`; otherwise either buffer/replay the callback under the new identity or explicitly reject and request a fresh snapshot. Never open a window in which a callback is accepted solely by `g1` or `epoch A`.

Callback acceptance predicate for data events:
`!disposed && g_captured == g_active && s_captured == s_active && epoch_captured == epoch_active && phase_allows_event`.
Snapshot-request correlation additionally includes its originating subscription ID; stale s1 completion must not clear s2's request even if both share epoch A and tick 12.

## Deterministic falsification matrix (specified, NOT executed)

Harness: step/insertion-order fake FIFO, monotone handle IDs and event journal; fake unsubscribe can synchronously invoke a stored callback, and canceled callbacks remain force-deliverable later. Journal fields include `retire`, `subscribe`, `unsubscribe`, `requestSnapshot`, `installProjection`, `phaseWrite`, `draw`, `DOMWrite`, `authorityCall`, `schedule`, and request-clearing. Snapshot and journal positions are compared at each callback boundary, not just at the final state.

| Case | Controlled sequence | Exact oracle |
|---|---|---|
| R10.1 late old delta | g1/s1/A/12 installed → reconnect to s2/A → unsubscribe s1 → force s1 delta A/13 → s2 snapshot A/20 | s1 event has empty effects suffix; s2 snapshot installs exactly once; no s1-derived tick 13 |
| R10.2 synchronous unsubscribe | g1/s1/A/12 → reconnect; `unsubscribe(s1)` synchronously calls s1 delta A/13 | `retire(s1)` precedes `unsubscribe(s1)`; nested callback has empty effects suffix, even though g1 and A match |
| R10.3 reversed delivery | g1/s1 → reconnect to s2; valid s2 snapshot A/20 arrives → late s1 delta A/13 | installed A/20 and all counters unchanged by late s1; no regression/resync caused by retired event |
| R10.4 false epoch safety | g1/s1/A/12 → reconnect s2/**A** → late s1 delta A/13 | reject solely by subscription mismatch; epoch equality and mount equality do not license old callback |
| R10.5 request collision | s1 request pending → reconnect s2 request pending → late s1 snapshot, error, finally callback | s2 request remains pending; old completion cannot clear/debounce/satisfy it or issue further requests |
| R10.6 new delta before snapshot | replacement s2 awaiting snapshot → s2 delta A/13 → s2 coherent snapshot A/20 | pre-snapshot delta rejected without projection mutation; coherent snapshot installs once |
| R10.7 reentrant replacement | s1 callback initially accepted → external notification triggers s1→s2 → old callback resumes | post-call subscription recheck prevents stale commit, draw, request or schedule; no resurrection |
| R10.8 nested teardown | `unsubscribe(s1)` synchronously emits s1 delta and triggers unmount twice | no stale effects or double unsubscribe, g1 teardown resources released exactly once, g2 if mounted later untouched |
| R10.9 epoch reset | g1/s1/A/12 → s2/B/0 snapshot → old s1/A/13 | B/0 persists; no acceptance based on numeric monotonicity across epochs |
| R10.10 exception | retire s1 → unsubscribe(s1) throws after emitting callback | s1 stays retired, no rollback/revival; s2 ownership and subsequent cleanup remain deterministic; error reported separately |

For every case: permute same-step insertion order; assert `unsubscribeCount(s1)==1`, `authorityCall==0`, and **zero old-callback mutations**, including state fields and request flags. Instrument each callback with a nested `staleEffects` journal so legitimate outer unsubscribe bookkeeping is not conflated with stale callback effects. Drain a bounded queue (≤1,000 deliveries); failure if it self-reschedules. Include malformed s1 payload/error callback as negative controls: even parsing/logging of untrusted stale content must not mutate application state. A callback fully completed before retirement can have authorized pre-retirement effects; the prohibited suffix begins at retirement.

## Verdict and gates

**NOT VERIFIED / IMPLEMENTATION ABSENT.** Exact candidate source review is complete; the table is an **executable-in-principle specification**, with **zero R10 cases executed** here. Existing four fixture tests (reported in the parent review) validate synchronous projection data, not subscription replacement. Do not convert their passing status into lifecycle evidence.

Acceptance requires (a) an actual adapter exposing subscription identity, producer epoch and cleanup ordering; (b) host-only deterministic fake scheduler implementing all ten schedules and verifying journal invariants; (c) an independent integration review that proves callback references cannot mutate old state after replacement; and (d) resolving the contract's greater-than-versus-contiguous-tick contradiction before interpreting accepted s2 deltas. No browser, GPU, npm, network Git, deploy, hardware or original source changes were performed.
