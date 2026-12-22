# Scene View R8/R9: observer provenance B1 — static audit

OCP `DIALECTIC-GRID-DG-SV-R8R9-OBSERVER-PROVENANCE-20261120-B1-20261120-BE850D`. Baseline `25b4265`, compared `agent/dg-scene-view-oracle-20261120`. HOST-only, original source untouched. **All schedules below are hypothetical counterexamples, not run tests.**

## Evidence / implementation boundary

- `docs/reviews/scene-view-r8-r9-dpr-fu.md:7-17,24-34,56-74` specifies a future normative freshness oracle, not a tested adapter.
- Candidate `docs/architecture/scene-view-v1-contract.md:3,7-9,40-44,53` (read using `git show agent/dg-scene-view-oracle-20261120:docs/architecture/scene-view-v1-contract.md`) explicitly disclaims production Rust export/browser adapter; `:22,26-28,34-36` separates presentation tick from authoritative world/rules.
- `docs/reviews/scene-view-restore-resize-seam-fu.md:9,23,27,31,43,48,52-55` records the missing adapter. `git ls-tree -r --name-only agent/dg-scene-view-oracle-20261120` contains proposed contract, fixtures and `tests/scene_view_contract.rs`, but no `src/scene_view.rs`. No DOM/GPU runtime behavior is proven by those fixture tests.

## Three different clocks

`sourceSeq` originates **when the size/DPR tuple is measured**; `deliveryOrdinal` originates when a queued callback executes; `liveSeq` is assigned to a fresh coherent `getBoundingClientRect()+devicePixelRatio` sampling transaction on callback delivery. These are not interchangeable. A late source measurement S1 can be delivered after S2, receiving a numerically greater callback ordinal. Ordering callback execution is therefore insufficient to order measurements.

**Token policy:** producer gives immutable `(mountGeneration,observerGeneration,sourceEpoch,sourceSeq,cssW,cssH,dpr)` when measuring, and consumer rejects any older, duplicate or alien-generation record. **Live-read policy:** validate active observer/mount, treat notification as invalidation only, then freshly sample CSS rect and DPR together, issue a new token, and ignore stale entry's stored dimensions. Disconnected observer notifications cannot authorize remeasurement. Never compare tokens from different epochs as if globally ordered. DPR-only changes require an independent trigger and fresh sample: ResizeObserver does not promise notification for a DPR-only change.

Newest zero/invalid tuple supersedes older valid tuple and suspends allocation; `NaN`, infinity, nonpositive DPR and overflow cannot fall back to old backing state. Context loss updates desired metadata only. Context restore invalidates old surface and remeasures CSS+DPR before allocations. No graphics event advances scene presentation tick or authoritative revisions.

## Eight adversarial schedules / fail-pass oracles

Notation: S=source measurement, D=delivery ordinal, L=fresh live measurement, O=observer lineage, P=surface lineage. Every PASS additionally requires stable scene tick/world/rules revisions and `authorityCall=0`.

| # | Schedule | FAIL | PASS |
|---|---|---|---|
| 1 | O1:S1=640×480@1, S2=320×240@1; deliver S2 D1 then S1 D2 | D2's fresh local ordinal rewinds to 640×480 | S1 rejected, CSS/backing 320×240; D2 zero effects |
| 2 | S1=400×300@1 D1; S2=200×150@2 D2; duplicate S1 D3/D4 | duplicate reallocates/overwrites size | S1 duplicates inert; 200×150 CSS, 400×300 backing |
| 3 | S1=640×480@1, S2=320×240@1; deliver S1 after S2; coherent liveRead L3=300×200@1.25 | use stale S1 rect with live DPR; false 800×600 tuple | live-read policy installs atomic L3 375×250 backing, or token policy retains S2; no mixed tuple |
| 4 | 320×240 CSS unchanged; DPR 1→1.5, no RO callback; explicit DPR trigger samples S2; stale S1 delivered | backing stays 320×240 or rewinds after trigger | backing 480×360, CSS unchanged; S1 inert |
| 5 | S1=640×480@1; S2=0×480@1 delivered; old S1 delivered; S3=640×480@NaN | latest-valid fallback allocates or coerces DPR | S2/S3 suspend with zero new allocation/draw until fresh valid S4 |
| 6 | O1 S1, disconnect; O2 reconnect S2=480×270@2 D8; old O1:S1 D9 | ordinal D9 or reset token accepts O1 | O1 generation fence; S2 remains, backing 960×540 |
| 7 | P1 valid S1; context lost; S2=200×100@1.25 during loss; restore P2; old P1 RAF and S1 delivery | allocation while lost, old surface resurrection | 0 lost allocations, 250×125 restored backing (or newer live sample), stale RAF inert |
| 8 | P1 lost; O1 disconnect; O2 S2=0×100@2; restore invalid; disposer delivers O1 late; O2 S3=200×100@2; unmount; force old restore/O2 callback | allocates on invalid restore or after unmount | only S3 creates fresh P2 400×200; no resurrection, handles effectively disposed once |

## Fake harness acceptance (not executed)

Deterministic bounded queue records measurement tokens at enqueue and delivery ordinals at dequeue; supports reorder, duplicates, force-delivery after disconnect/cancel, coherent live-read overrides, DPR-only signal, context loss/restore, reentrant disposal, unmount. Log observer identity, desired size, CSS/backing, allocation, draw, RAF, disposal and authority calls. For stale deliveries require empty graphics-effect suffix; for invalid records no allocation/draw; for lost/unmounted no allocation. Every successful draw must share one CSS/DPR/backing token and current mount/surface lineage. Enumerate all eight schedules and tie permutations, inspect minimal counterexample. **Current verdict: OPEN / not proven implemented, neither runtime PASS nor observed runtime defect.**

## Follow-ups

1. Independent deterministic source-token vs live-read fake harness; no browser/GPU.
2. Static audit of DPR-only trigger reattachment, including media query/dpr transitions and duplicate listener cleanup.
3. Reconnect/restore generation and reentrant cleanup seam; force old observer events after unmount, prove zero effects.
