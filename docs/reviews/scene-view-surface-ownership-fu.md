# Scene View — R4/R8/R9 surface ownership follow-up (static audit)

Canonical OCP: `DIALECTIC-GRID-DG-SV-SURFACE-OWNERSHIP-FU-20261120-8015D9-A-20261120-45A5E6`  
Parent: `DIALECTIC-GRID-20261120-SCENE-TEARDOWN-GRAPHICS-VISIBILITY-20261120-8015D9`  
Scope: HOST-only static source review. No browser, GPU, npm, network Git, dynamic lifecycle execution or production-source modification. Candidate is `agent/dg-scene-view-oracle-20261120` (commit `c91888f`), not an installed renderer.

## Source anchors and evidence limits

- `docs/architecture/scene-view-v1-contract.md:3,7-9` **in candidate**: proposed read-only schema, not a production Rust export or Arcade adapter; current Rust renderer is terminal-oriented. Thus no existing GPU-handle lifecycle may legitimately be marked correct or failing on runtime evidence.
- Candidate `docs/architecture/scene-view-v1-contract.md:28,34-36,42-44`: producer-local presentation tick, atomic deltas, disposable animations/caches, and obligations for context loss, resize, suspension and unmount.
- Candidate `tests/scene_view_contract.rs:214-259`: textual fixture applies contiguous tick +1, clones and validates a logical Scene, then atomically installs it; **no graphics handles** are allocated. `tests/scene_view_contract.rs:269-289` exercises parsing/determinism, not RAF or GPU disposal.
- `docs/reviews/scene-view-teardown-races-followup.md`, “Fake scheduler and reference model” and R4/R8/R9 rows: specifies canceled-callback forced delivery and identity fences. `docs/reviews/scene-view-teardown-surfaces-check.md`, “Minimal deterministic surface oracle” and “Concrete leak/resurrection counterexample”: specifies per-surface ownership and a missing-handle leak scenario. Both are design assertions, not executed measurements.
- Candidate `docs/architecture/scene-view-v1-contract.md:34-36` has a semantic ambiguity: “strictly greater” tick while gaps require resync; fixture `tests/scene_view_contract.rs:224-225` explicitly enforces +1. This affects projection acceptance, **not** GPU disposal authority.

## Handle-ID / ownership matrix (required future adapter semantics)

All IDs below are invented fake-scheduler tokens, **not observed runtime allocations**. `g` = mount generation, `s` = surface generation. Registry key is at least `(g,s,handle_type,handle_id)`, with a separate active callback identity; never use a singleton texture pointer or only `mounted`.

| Handle / fake IDs | Creation and sole owner | Replacement / teardown duty | Late delivery and injected failure |
|---|---|---|---|
| Surface `S0(g1,s0)`, `S1(g1,s1)`, `S2(g1,s2)` | Mounted renderer's surface registry; ID unique even on same DOM canvas | Mark old `s` invalid **before** releasing all descendants; restore owns fresh ID | Lost or obsolete surface never becomes owner of restored handles; failed constructor leaves no published live surface |
| Texture `T0@S0`, `T1@S1`, `T2@S2` | Surface-specific registry, registered synchronously immediately upon successful API allocation | Exactly one effective dispose per allocated handle, including abandoned partial builds | Upload callback `C0` must verify `g,s,request_id`; failed upload cannot orphan a newly allocated `T3` |
| Buffer/program/framebuffer `B_i,P_i,F_i@S_i` | Each allocation registered separately under `S_i` (not only final composite) | Attempt all releases even if first release throws; preserve failed entries for retry/error reporting | If `P_i` creation throws after `B_i`, `B_i` is still disposed; any successful allocation before a throw remains discoverable |
| RAF `R0(g1,s0)`, asset `C0(g1,s0)` | Active request-ID tables with captured generations | Cancel/inactivate before surface release; cancellation does not erase queued delivery | Forced delivery of inactive request is a strict no-op: zero draw, upload, allocation, schedule |
| Resize observer `O0(g1)`, context listeners `L0(g1,s0)` | Mount listener registry; surface listeners also bind surface ID | Disconnect/remove exactly once; invalidated callback ID retained for stale-event rejection | Duplicate `O0` cannot revert latest size; stale `L0` cannot lose `S2` |
| Producer subscription `Q0(g1,epoch A)` | Mount-level data lineage, independent of surface handles | Unsubscribe at unmount, not necessarily on resize; reject stale epoch | Context loss must not advance source tick or authoritative revisions; snapshot reconciliation only when continuity uncertain |

**Accounting oracle:** `allocated = live ∪ disposed ∪ release_failed` for each handle ID, with disjoint sets; after successful final teardown `live=∅` and `release_failed=∅`; external disposal count exactly 1 for each allocated handle. If a disposal API throws, do **not** claim “disposed once” without knowing its effect: retain `release_failed`, continue other releases, and report uncertainty. Retry policy must distinguish “threw before effect” from “effect occurred then threw” to avoid unsafe duplicate disposal.

## Minimal falsifiable leak counterexample (R8 → R4 → R9)

1. `mount(g1); alloc S0; alloc T0@S0; queue C0(g1,s0)`.
2. `resize(640×480)` replaces `S0` with `S1`, allocates `T1@S1`, but naïve implementation overwrites a global `texture=T1` without recording `T0`. Already `T0` is unreachable for teardown.
3. `contextlost(S1)` invalidates `s1`; `dispose(T1)` throws **before** `dispose(S1)`. A monolithic cleanup aborts, leaving `S1` live.
4. `resize(320×240)` while lost only updates desired size. `restore` allocates `S2,T2` at 320×240.
5. Force `C0` after restore. If it checks only `mounted`, it allocates `T3@S2` without registry insertion, or uploads to stale `T0`. Final unmount releases only `T2`; `T0,T3` leak and potentially `S1` leaks. No valid callback should be able to allocate `T3`.

This is a **hypothetical counterexample to a naïve implementation**, not a defect demonstrated in existing code. Stronger fault variant: allocate `B2`, then throw on `P2` before publishing `S2`; aborting whole build without a local rollback list leaks `B2`. A successful `allocate` that invokes a synchronous callback before registry insertion also permits unowned allocations; register/invalidate before exposing callbacks.

## Two explicit scheduler permutations

Fake scheduler preserves canceled callbacks and can force-deliver them; monotone unique IDs; audit every external API call. All expected results are **future test requirements**.

**Permutation A — R4 loss versus queued work (same scheduler step)**

- A1: `RAF(R0) → contextLost(L0) → asset(C0) → restore(L1) → delta(A/13)`.
  A pre-loss RAF can draw once with `S0`; loss then invalidates `s0` before dispose. After loss `C0` is inert, restore allocates only `S1`, delta accepted only if producer lineage remains coherent.
- A2: `contextLost(L0) → RAF(R0) → asset(C0) → delta(A/13) → restore(L1)`.
  `R0,C0` must be strict no-ops; lost-phase delta either installs coherently offscreen or triggers one snapshot. Restore must never reuse `S0` or make an unverified projection current.
- Fault injection in both: `dispose(T0)` throws, then release `B0,P0,S0` still attempted. Observe `release_failed(T0)` and *no* stale allocation or authority call.

**Permutation B — R8 resize versus R9 loss/restore**

- B1: `resize(640×480) → lost → resize(320×240) → restore → forced observer(O0,640×480) → forced RAF(R0) → forced asset(C0)`. Final `S2` uses 320×240/latest DPR; old callbacks inert, zero retained handles for `S0,S1`.
- B2: `lost → resize(640×480) → resize(320×240) → restore → forced asset(C0) → forced observer(O0,640×480) → forced RAF(R0)`. Lost-phase resize never allocates GPU objects; restoration creates exactly one new current surface at 320×240. Old observer event must be rejected by observer/request/resize revision, not simply by `g` because `g1` remains mounted.
- Inject `allocate(P2)` throw after `allocate(B2)` in each: no published partial `S2`, rollback/dispose `B2`, no next RAF until a coherent valid surface exists. If release itself throws, report `release_failed` rather than claiming no leak.

## Independent check and open questions

**Independently checked statically:** candidate contract `3,7-9,28,34-36,42-44`; candidate fixture `214-259,269-289`; both requested review notes; Git candidate stat confirms only specification, fixtures and fixture tests. No lifecycle test executed; no proof that future adapter implements these invariants.

1. Define a fake ownership ledger with per-handle allocation and fault-phase release semantics (before-effect versus after-effect throw), and run R4/R8/R9 with exact counted API calls. This is distinct from a renderer implementation.
2. Resolve whether resize destroys GPU objects or only resizes backing buffers; map Arcade sprite/UI resource creation and disposal APIs with evidence before making ownership claims.
3. Specify resize observation versioning independent of `mount_generation` and `surface_generation`, because delayed observer callbacks may carry a valid mount ID but stale dimensions.
4. Confirm tick gap semantics and lost-phase producer subscription handling before asserting projection continuity after restoration.
