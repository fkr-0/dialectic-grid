# R4 asset / RAF / projection-continuity falsification — static review

OCP: `DIALECTIC-GRID-DG-SV-RESTORE-R4-ASSET-PROJECTION-20261120-20261120-6CD081`  
Follow-up identity: `DG-SV-RESTORE-R4-ASSET-PROJECTION-FU-20261120-C`  
Parent: `DIALECTIC-GRID-DG-SV-RESTORE-RESIZE-SEAM-FU-20261120-8015D9-C-20261120-8C826B`  
Baseline: `25b4265`; read-only candidate: `agent/dg-scene-view-oracle-20261120`. HOST only.

## Verdict / scope of proof

**R4 remains unverified: no production Scene View browser/Arcade adapter exists in the inspected candidate.** The candidate contract declares itself a proposal and fixture oracle rather than a production Rust export (`git show agent/dg-scene-view-oracle-20261120:docs/architecture/scene-view-v1-contract.md:1-9,40-44,53`). Its delta application is test-local and transactionally clones/commits (`git show agent/dg-scene-view-oracle-20261120:tests/scene_view_contract.rs:214-259`); its tests check fixture parsing and acceptance (`:269-289`), not context loss, asynchronous image loading, canceled RAF callback delivery or cleanup. No browser, GPU, Node/npm, Rust runtime test, network Git, deployment or production source edit was performed. The schedules below are **falsifiers to implement**, not observed passes.

Arcade's Canvas sprite call accepts an already supplied `CanvasImageSource` and drawing context and returns synchronous frame geometry (`/home/user/code/arcade-runtime/src/index.d.ts:473-501`; `src/index.js:1296-1302,1311-1365`, as cross-referenced in `docs/reviews/scene-view-arcade-raf-fence.md`). Its contact sheet places image loading and URL ownership with the caller (`src/index.js:1453-1464`); the sprite entrypoint provides no Scene View RAF/subscription/decode ownership. The optional Pixi runtime and stage disposers (`src/index.d.ts:2230-2269,1766-1775`) are distinct interfaces, not an adapter guarantee. `src/world.rs:4-8,30-32` fixes global coordinates and 144×20 dimensions; it is not a scene presentation clock.

## Explicit state / independent clocks

Model a pure harness (not existing code):

- `M=(mountGeneration,live,subscriptionId,producerEpoch,projection,phase,resyncPending)`, with projection `P=(canonicalBytes,renderTick,worldRevision,rulesRevision)`; never mutate a published `P`.
- `S=(surfaceId,surfaceGeneration,contextState,ownedHandles,desiredSize)`; each asset request captures `(mountGeneration,surfaceGeneration,requestId,assetKey)`. New context creates new `surfaceId` even if DOM canvas is reused.
- `RAF=(id,mountGeneration,surfaceGeneration,sizeRevision,projectionIdentity)`; only a matching current token may clear `pendingRAF`, paint or schedule another frame. Cancel is advisory; fake scheduler must force-deliver old closures.
- `Ledger[id]=(owner:adapter|borrowed,createdAt,releaseAttempts,effectiveReleases,currentSurface)`; clear ownership before invoking an external disposer. Adapter-owned handles have one effective release and no surviving owner after unmount; borrowed handles have zero adapter releases.
- `Log` counters: draws, allocations, attaches/uploads, RAF requests/cancels, scene and DOM installs, resync requests, asset release attempts/effects, unsubscribe, authority calls. A throwing authority spy must be installed; `authorityCalls=0` across every schedule.

The candidate contract calls `render_tick` a presentation sequence separate from world and governance revisions (`contract:28`); delta requires base equal installed tick, strict increase and resync for gaps (`:34-36`). The fixture Oracle **instead enforces exactly `bt+1`** (`tests/scene_view_contract.rs:221-230`). Choose contiguous +1 as the provisional reject-safe harness policy; a producer-supported cumulative-delta rule needs a new explicit contract and coverage proof. Do not equate a context restore, animation frame, image completion or consumer resubscribe with one source tick.

## R4 fault/permutation matrix — normative, unexecuted

Initially coherent `P_A=(Abytes,t12,w2,r1)` in epoch A, mount g1, active surface S1, unless a row states otherwise. `Z` means a forced **stale callback** leaves every log side effect count unchanged (including cancel/RAF/snapshot/DOM/authority), and leaves P, tick, epoch, surface ownership and pending current RAF identical. Cleanup explicitly invoked by a legitimate event is counted separately. Each row runs with a FIFO fake scheduler, then with the named tied-event order reversed; total bounded to 1000 injected events per run.

| ID | Deterministic delivery order / injection | Expected immutable/cleanup assertion; falsifying failure |
|---|---|---|
| R4.1 late successful decode | request image q1(S1) → context loss fences S1, cancels r1, retires its resources → restore S2 → resolve q1 to owned bitmap b1 | q1 cannot upload/attach to S2, allocate new handle, draw, install P or schedule RAF; close orphan b1 exactly once; S2 remains sole current surface. Failure: only g1 checked, not surface generation. |
| R4.2 late failed decode | q1(S1) and independent q2(S1) → loss/restore S2 → reject q2 (decode fault) → resolve q1 | reject is handled with zero unhandled rejection/scene change; b1 closed once; no old error fallback texture or notice written onto S2. Two independent promises are required (one promise cannot both resolve and reject). |
| R4.3 canceled RAF after restore | install P_A → queue r1(S1) → loss/cancel r1 → restore S2/queue r2 → force r1 → fire r2 | forced r1 satisfies Z and cannot clear r2; r2 paints **only** P_A and S2 if producer continuity remained valid; at most one pending current RAF. Swap r1/r2 delivery and compare final P. |
| R4.4 restore before queued producer gap | loss S1 → restore S2 → queue delta A:base12→tick14 (no cells) → image S2 resolves → RAF | delta rejected, P_A byte-for-byte and tick12 preserved; set AwaitSnapshot and request exactly one full coherent snapshot; no RAF may paint an invented t14 or mixed tiles. Rendering P_A while awaiting snapshot must follow an explicit stale-frame policy, never claim t14. |
| R4.5 gap before restoration | loss S1 → deliver A:12→14 → duplicate gap → restore S2 → deliver late A:12→13 → coherent full snapshot A:t20 → RAF | first gap triggers one request (mark pending **before** call); repeats and old delta cannot install; restored drawing waits for chosen coherence policy; only snapshot A:t20 atomically replaces P_A; authority=0. Reverse snapshot/late-delta order and reject the stale delta. |
| R4.6 reentrant snapshot request | loss → receive A:12→15 → requestSnapshot synchronously emits another gap and stale A:12→13 → callback returns → restore | pending flag is set before request; exactly one request; all nested deltas leave P_A untouched; no partly applied world/rules; no producer tick manufactured by restore. |
| R4.7 epoch ABA | gap A → unmount g1 → remount g2, accept authenticated snapshot B:t0 → force queued A:t13 and old A full snapshot → image q1(g1) resolves | both old producer callbacks satisfy Z; old bitmap released once; B canonical bytes/t0/epoch B unchanged. Tick zero is permissible only with authenticated new producer epoch, not overflow/rewind within A. |
| R4.8 abort/dispose reentrancy | q1(S1), owned URL u1, RAF r1 → loss invalidates S1 → abort synchronously delivers q1 completion and another loss → disposer(u1) throws → restore S2 | fence precedes abort; q1 cannot attach; orphan close once; u1 release attempted once and failure recorded; remaining handles all attempted exactly once despite throw; nested loss no duplicate cleanup. Restoration cannot inherit dirty S1 handles. |
| R4.9 teardown while restored asset pending | loss → restore S2 → q2(S2) → queue r2 → unmount invalidates g1 → force r2 and resolve q2 → invoke unmount twice | r2 and q2 cannot create/revive S2 or publish DOM/scene; owned decoded result released once, borrowed image not closed; all old live resources released once, unsubscribe/cancel once, second unmount no-op. |
| R4.10 active-positive and cancellation negative control | current q2(S2) resolves then active r2 fires; separately deliver canceled r1 by force | active q2 may attach exactly one owned asset and r2 paints one coherent P; forced r1 enters callback yet satisfies Z. A harness that merely drops every callback or never delivers canceled closures is invalid. |
| R4.11 projection validation late after await | begin validation of A:t13 async → loss/restore S2 → accept coherent A:t20 snapshot → resume validator of t13 | fence and installed projection identity rechecked at commit: P20, DOM20 and tick20 remain; old validator does not allocate or schedule. No async transaction installs its staged mutable partial scene. |
| R4.12 disposer and duplicate resource alias | same borrowed image referenced by two sprite instances, owned bitmap b1 used by two handles; loss → release order reversed; one release callback throws | borrowed close count=0; b1 effective close=1 after final owned reference and no use-after-close; all owned handle release attempts accounted for. Per-sprite unqualified `bitmap.close()` twice is a failure. |

For R4.1/R4.3/R4.4/R4.8 explicitly swap loss/restore with the tied completion/RAF/delta at a single scheduler boundary. The completion before the fence can have valid S1 effects; completion after it must be inert except release of its own orphan result. Never compare effect counts across these two cases without distinguishing lawful pre-fence work.

## Projection / tick invariants and authority spy

For each event, record an immutable canonical projection digest and explicit tuple `(epoch,tick,world,rules)` *before and after*. Graphics-only events (loss, restore, asset success/error, RAF, resize, unmount) must keep the entire tuple and canonical bytes unchanged. Valid delta A:12→13 must first verify `(baseTick,baseWorld,baseRules)==(12,2,1)`, before-material IDs and unique sorted cells; only then commit a whole new `P13` (`tests/scene_view_contract.rs:221-259`). On any gap, stale base, wrong epoch, overflow, decode fault, or partial failed validation, preserve P and enter a single-flight snapshot wait; a full snapshot is itself epoch-authenticated and atomic. Test-local fixture equality/byte determinism (`:269-289,315-344`) does not assert browser continuity.

The fake authority port must expose all game/world/governance mutation entrypoints as **throwing spies**, with zero invocations even on graphics fault injection. Do not invoke `World::tile`/render helpers as if these granted write authority. A passing static source review establishes only a specification; the absence of a production adapter prevents any assertion that the spy was actually exercised.

## Distinct independent follow-ups (operator dispatch requested)

1. **R4-FU-A, decode ownership:** deterministic test-only ledger with delayed resolve/reject, shared borrowed image, owned bitmap/URL and throwing disposer; positive active-decode control. Own isolated fixture/review path; no production edit.
2. **R4-FU-B, RAF/context scheduler:** forced canceled RAF after context generation replacement, pending-token comparison, reversed tie order, synchronous abort callback, max one current RAF; own independent test-only scheduler path.
3. **R4-FU-C, producer continuity:** independent epoch-aware delta/snapshot state-machine falsification for 12→13/14/15, reentrant resync, B:0 remount and stable immutable DOM/projection bytes; own separate report/fixture path.

All follow-ups remain HOST-only, with no browser/GPU/npm/network Git/deploy or authority writes. Their executable results must be inspected, not inferred from dispatch receipts. Each child must inherit the complete mandatory recursive-delegation and special campaign rules from the task prompt.

## Final classification

**STATIC SPECIFICATION ONLY / R4 INTEGRATION UNPROVEN.** No claim of observed runtime correctness. Required implementation evidence is missing: actual adapter registrations, asset/RAF ownership and source-epoch fencing. R4 cannot be marked passing on the candidate fixture oracle alone.
