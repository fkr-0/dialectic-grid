# R4 decode / URL / bitmap ownership — independent static ledger

- OCP: `DIALECTIC-GRID-R4-DECODE-LEDGER-20261121-20261121-463A0B`
- Follow-up: `DG-SV-R4-DECODE-LEDGER-FU-20261121-A`
- Parent: `DIALECTIC-GRID-DG-SV-RESTORE-R4-ASSET-PROJECTION-20261120-20261120-6CD081`
- Baseline: `25b4265de3afcd0847f22a4fe389b73e6662857a`
- Candidate: `agent/dg-scene-view-oracle-20261120`, comparison only.
- Scope: **STATIC ONLY**. No browser, GPU, npm, network Git, production source changes or runtime adapter tests.

## Evidence and boundary

The candidate calls itself a *proposed contract and fixture oracle*, explicitly not a production Rust export or network format (`git show agent/dg-scene-view-oracle-20261120:docs/architecture/scene-view-v1-contract.md:1-9`). The same contract requires context-loss/resize/unmount cleanup but supplies no adapter implementation (`:40-44,53`). The test-only `Scene` contains tiles/revisions/viewport/overlays, no image, URL, bitmap, graphics handle or async owner (`git show agent/dg-scene-view-oracle-20261120:tests/scene_view_contract.rs:26-36`); `apply_delta` stages a clone before committing (`:214-259`). Fixture tests (`:269-289,315-344`) cannot prove browser resource lifetimes. Parent review `docs/reviews/scene-view-r4-asset-projection-fu.md` R4.1/R4.2/R4.8/R4.9/R4.10/R4.12 is the source of the adversarial schedules.

## Deterministic host-only ownership model (normative harness, not implemented adapter)

Maintain `mountGeneration`, `surfaceGeneration`, `live`; each request captures both generations and a unique request id. Increment/fence **before** cancel/abort/dispose, and compare both tokens again immediately before any attach/upload/DOM write. An async completion always owns its newly produced result until either transferred to the current surface or released as an orphan. A rejection yields no result to release and must be caught.

Use one identity ledger entry per actual bitmap object and one per object URL (not per sprite). Each entry has immutable `kind`, `owner` (`borrowed` or `adapter`), `refCount`, `retired`, `attempts`, `effects` and optional `releaseError`. Multiple sprite/handle references increment the count only when adapter-owned; decrement once per removed owned reference. At final zero, set `retired=true` **before** invoking external `close()` or `revokeObjectURL()`. On a thrown disposer, retain `attempts=1, effects=unknown` and error, proceed with every other release. A throw cannot prove effective cleanup. Borrowed images are never closed/revoked by the adapter. On an orphan owned bitmap, no references transfer: retire immediately exactly once. A canceled request that resolves later must be handled identically.

Counters: `postFenceAttach=0`, `postFenceUpload=0`, `postFenceDomWrite=0`, `authorityCalls=0`; `ownedBitmapCloseAttempts<=1`, `ownedUrlRevokeAttempts<=1`, `borrowedReleaseAttempts=0`. Effective release equals one **only if** mock close/revoke succeeded. Retain distinct attempted/effective counters; never call a throwing external disposer twice under a claim of exactly-once success. Set owner state before callbacks because abort/dispose may synchronously reenter teardown.

### Event-script matrix and expected oracle

| Script | Injection / order | Required assertion |
|---|---|---|
| D1 delayed success q1 | q1@S1; fence S1; restore S2; q1 resolves owned b1 | b1 close attempted/effective 1, no S2 transfer, post-fence attach/upload/DOM 0 |
| D2 delayed rejection q2 | q1@S1 + distinct q2@S1; fence/restore; q2 rejects; q1 resolves b1 | q2 caught, zero effects; b1 closed once; no stale error UI |
| D3 shared borrowed | two sprites share externally supplied image x; teardown both, reversed | x close/revoke attempts 0; no use-after-teardown |
| D4 refcounted owned bitmap | handles h1,h2 both retain b1; remove h1 then h2 and reverse | count 2→1→0; close exactly once after final remove; never close while h2 live |
| D5 object URL | own u1, references h1/h2; retire after final reference | `revokeObjectURL(u1)` once; no revocation for borrowed URL; no revival |
| D6 throwing disposer | own b1, u1, b2; fence; u1 disposer throws; nested dispose | all three attempts once, u1 effect UNKNOWN, b1/b2 effective once; error logged; repeated teardown inert |
| D7 active control | qActive@current S2 resolves b2; paint current frame | one lawful attach/upload; bitmap remains live until teardown then closes exactly once |
| D8 double unmount | q2@S2 pending; unmount twice; force canceled RAF; q2 resolves | no attach/upload/DOM, at most one orphan close, no duplicate release |
| D9 timing reversal | run completion→fence and fence→completion separately | pre-fence attach may lawfully occur; post-fence completion only releases orphan; both end without leaks |

A deterministic fake scheduler must force delivery of canceled callbacks and flush rejected promises; otherwise D2/D8 give vacuous passes. Assert the *active* D7 positive control actually attaches and uploads. Reset log/ledger per run and deliver each event order independently. Include a throwing authority spy for every game/world/governance command port and assert zero calls.

### State-transition sketch

```text
resolve(request, value):
  if request already settled: reject duplicate completion
  mark settled
  if !live || request.mount != mountGeneration
      || request.surface != surfaceGeneration:
    retireOwned(value)  # borrowed => no release
    return
  retainOwned(value)
  attach(value)         # after same-generation synchronous check
  # If attachment can reenter/await: recheck generations at commit boundary.

retireOwned(resource):
  if borrowed || retired || refCount > 0: return
  retired = true       # BEFORE user/disposer callback
  attempts += 1
  try: dispose(resource); effects += 1
  catch error: releaseError = error  # effect remains UNKNOWN, continue

onFence():
  live/surface generation invalidated first
  detach all handles and decrement each owned identity exactly once
  cancel/abort requests; reentrant callbacks see invalid generation
  drain all resources despite individual disposer errors
```

Note: JavaScript `close()` and URL revocation can be idempotent or observationally opaque; `effects=1` is *mock-observed effective release*, not proof about browser internals. A detached resource that an external owner retains cannot be closed by this adapter.

## Verification executed

- `git rev-parse HEAD` → `25b4265de3afcd0847f22a4fe389b73e6662857a`.
- `git status --short` → `?? agent-prompts/`, `?? bridge.yml`, `?? docs/release-review/`, `?? docs/reviews/`, `?? prompts/`; existing dirty/untracked trees were preserved.
- `git show agent/dg-scene-view-oracle-20261120:docs/architecture/scene-view-v1-contract.md` → returned contract text, exit 0.
- `git show agent/dg-scene-view-oracle-20261120:tests/scene_view_contract.rs` → returned fixture oracle, exit 0.
- No harness executed: **all D1–D9 are unexecuted falsification specifications**, not passing tests. No production adapter present to bind to these invariants.

## Three independent OCP follow-ups proposed for operator dispatch

1. **DECODE-FU-OWNED-IDENTITY**: own a uniquely named host-only test fixture; implement D3/D4/D5 alias identity, final-ref close/revoke, borrowed exclusions and reverse-release permutations; output exact host command/results and source-line citations; no production edits.
2. **DECODE-FU-ASYNC-ORDER**: independent pure host scheduler for D1/D2/D7/D8/D9; force canceled callback delivery and promise rejection capture; active-positive control mandatory; report counters and every tie-order outcome.
3. **DECODE-FU-DISPOSER-REENTRANCY**: isolated D6 harness with synchronous abort completion, URL revoke throw, nested loss and double unmount; distinguish attempts/effects/UNKNOWN, verify all unrelated disposers are still attempted.

These three scopes must carry the full recursive delegation contract and HOST-only limitations from the dispatched task. They are proposals until canonical operator receipts prove creation and delivery. Do not treat dispatch as verification.

## Verdict and remaining integration gates

**STATIC SPECIFICATION ONLY; R4 DECODE OWNERSHIP UNPROVEN.** A host-only executable fake-resource harness, independent review of its assertions, a real adapter binding, and subsequently authorized browser/graphics evidence are still needed. No graphics fault may obtain gameplay/governance authority. Exactly-once effective disposal cannot be asserted for a disposer that throws.
