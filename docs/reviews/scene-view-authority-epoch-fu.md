# DG-SV-AUTH-FU-EPOCH-20261120-B — identity and coalescing falsification

OCP: `DIALECTIC-GRID-SCENE-VIEW-AUTHORITY-EPOCH-20261120-20261120-96354A`. Parent: `DIALECTIC-GRID-20261120-SCENE-TEARDOWN-PROJECTION-AUTHORITY-20261120-9B3172`. Baseline: `25b4265de3afcd0847f22a4fe389b73e6662857a`; candidate: `agent/dg-scene-view-oracle-20261120` (`c91888f`). Host-only static review. **No implementation success or dynamic adapter verification claimed.**

## Repository evidence

- Candidate `docs/architecture/scene-view-v1-contract.md:3-9,28-36`: proposed presentation-only schema, no production export, no explicit epoch/subscription. Line 34 permits `render_tick > base_render_tick` whereas line 36 demands resync for missing ticks.
- Candidate `tests/scene_view_contract.rs:25-46`: Scene contains projection/tick/revisions but **no producer epoch, subscription ID, mount generation or request token**. `canonical_bytes` is test-local, not wire format. Absence in this fixture **does not establish** absence in a future adapter.
- Candidate `tests/scene_view_contract.rs:206-265`: `apply_delta` checks exact base triple, `tick == base.checked_add(1)`, nonrewinding revisions and transactionally stages clone before assignment. `:269-344`: four fixture tests, without async adapter callbacks or authority spies.
- Candidate `fixtures/scene-view-v1/missing-delta.scene:1-6` tests 12→15, `stale-delta.scene:1-6` tests base 11, `edit.scene:1-7` positive 12→13.
- `docs/reviews/scene-view-lifecycle-ticks.md:26-36,43-52,57-66` prescribes epoch/overflow/generation fencing, explicitly not verified runtime behavior.
- `docs/reviews/scene-view-teardown-races-followup.md:20-44,56-73,80-82` gives R10 (reconnect s1→s2), R11 (gap 12→14), R12 (MAX overflow) and resync invariant; all are proposed traces.
- `docs/reviews/scene-view-teardown-authority-check.md:28-52,63-74` records existing authority/rejection specification and lack of dynamic test evidence.

## Adapter contract required for acceptance

State `(g,s,e,phase,P,t,w,r,pending,request_id)`: mount generation g, active subscription s, producer epoch e, phase Detached/AwaitSnapshot/Live/Disposed, complete immutable projection P, presentation tick t, world/rules revisions w/r, pending request identity. Every callback captures g/s/e and optionally request ID. Identities are opaque: tick rewind or an untrusted snapshot label cannot establish a new epoch. Only an authenticated coherent snapshot on active subscription via explicit lineage handshake may switch A→B. If a same-subscription epoch handshake cannot be authenticated, allocate a fresh subscription.

**Callback entry ordering:** reject disposed/wrong g, s, e, request token *before* any mutation, snapshot request, draw/RAF, DOM operation or allocation. For a current-lineage gap, mark AwaitSnapshot and install pending token **before** invoking requestSnapshot (which may synchronously callback). At most one outstanding request per active generation and producer lineage. Reject every delta while pending; malformed/stale snapshot cannot clear pending. Matching coherent snapshot atomically installs P and clears exactly its request. Epoch replacement retires prior request and fences old callbacks. Unmount invalidates g before unsubscribe or disposal can reenter. Read-only requestSnapshot is not gameplay authority.

## Reproducible deterministic schedules

| Step | g/s/e and injected event | Required oracle observation |
|---|---|---|
| G1 | mount g1, subscribe s1, coherent A/12/W2/R1 | Live P_A12, pending none, authorityCalls=0 |
| G2 | queue g1/s1/A delta 12→13 and A snapshot 20; do not deliver | P unchanged |
| G3 | unmount g1; mount g2, subscribe s2; authenticated B/0/W2/R1 snapshot | P_B0 installed once, g1 invalid before teardown callbacks |
| G4 | force queued g1/s1/A delta, snapshot and completion, including synchronous unsubscribe callback | P_B0 bytes unchanged, g2 request count unchanged, no resurrection/draw/authority |
| G5 | valid g2/s2/B 0→1; spoof B snapshot via old s1; spoof A through s2 | only valid B delta installs; spoofed snapshots do nothing |
| S1 | mount g7/s7/A, coherent A/12/W2/R1 | Live P_A12 |
| S2 | current A delta base12→14 empty changes | reject gap; P_A12 stable; set pending A token; request count A=1 |
| S3 | requestSnapshot synchronously emits A 12→13 and malformed A snapshot | both rejected while AwaitSnapshot; pending remains, request count=1 |
| S4 | repeat gap, stale A/11, duplicate A/12, contiguous A/13 in either order | zero installs; same pending token; zero additional requests |
| S5 | explicit authenticated same-subscription B handshake, coherent B/0 | P_B0 atomic; A token retired; A callbacks fenced |
| S6 | force late A/20 completion/snapshot/delta; then valid B 0→1 | A zero effects; B installs P_B1 once |
| S7 | B base1→3 gap, nested B malformed callback | one new B request (independent of retired A request); P_B1 unchanged until matching coherent B snapshot |
| M1 | g9/s9/A snapshot A/MAX; inject MAX→0 and MAX→MAX | both reject without wrap/panic; P_MAX fixed; exactly one resync |
| M2 | unmount g9 with synchronous unsubscribe callback A/0; mount g10/s10/B coherent B/0 | old callbacks zero effects; new B accepted only with authenticated lineage |
| M3 | force g9 completion and spoofed B snapshot through s9 | P_B0 and B pending state untouched |

Negative controls: identical numeric ticks A/12 and B/12; reused producer string/DOM node but different g/s; wrong g/s/e/request ID; opposite insertion order for equal-time callback and teardown; invalid schema, bad base/revisions/cells; MAX overflow, duplicate snapshot; current-lineage request throw, throwing unsubscribe and snapshot parse. Test that throwing request never causes unbounded synchronous retry or a silent pending-token reset. The exact retry/terminal-failure policy remains to be specified.

## Harness acceptance and explicit uncertainty

- Host-only fake scheduler ≤1000 events, queue IDs, deterministic forward/reverse equal-time ties and forcibly delivered canceled callbacks. Test synchronous requestSnapshot and unsubscribe callbacks, double unmount, request success/failure and stale completion.
- For each event assert frozen full P (tiles, viewport, player, overlays, world/rules/tick), phase and `(g,s,e,request_id)`, request counts per lineage, live handles and ordered audit suffix. Zero graphics resurrection, DOM/RAF scheduling or authority calls from stale callbacks.
- Throwing spies cover game commands/collision, world edits, governance/federation mutation and exploration ticks; compare authoritative world/game/exploration snapshots bit-for-bit before/after accepted presentation updates and every rejection/exception.
- Positive controls: coherent snapshot, exact-base 12→13 and B/0→1 install once; successful matching snapshot clears matching pending. Negative controls: A/12→14 gap, stale, wrong identities, request-token collision, synchronous nested delivery, B label spoof and MAX overflow.
- Distinguish test-local strict contiguous policy `checked_add(1)` from contract's broader `>`; choose one and amend contract or prove cumulative-range semantics. Rules-revision overlay completeness and snapshot provenance are unimplemented specification requirements, not passing tests.
- **Result: conditional acceptance specification only.** No asynchronous code/harness executed; the candidate fixture alone cannot prove lifecycle coalescing, epoch fencing or zero gameplay authority calls.

## Narrow follow-ups

1. `DG-SV-AUTH-EPOCH-LINEAGE-FU`: independently falsify g/s/e spoof, reconnect and epoch handshake; own separate review artifact.
2. `DG-SV-AUTH-RESYNC-REENTRANT-FU`: fake scheduler to test request-token coalescing and nested synchronous callbacks; own separate artifact.
3. `DG-SV-AUTH-OVERFLOW-AUTHORITY-FU`: MAX/exception and throwing authority-spy seam; own separate artifact.

Each follow-up is host-only with original repo read-only, no browser/GPU/npm/network Git/deploy. A dispatched task requires distinct OCP delivery receipt; prompt preparation alone proves nothing.
