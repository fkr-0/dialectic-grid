# R4 overlay atomicity, u64 overflow and authority-spy oracle

**Identity:** `DG-SV-R4-OVERLAY-OVERFLOW-FU-20261121-F`; dispatched `DIALECTIC-GRID-20261121-R4-OVERLAY-OVERFLOW-20261121-75FE23`; parent `DIALECTIC-GRID-R4-EPOCH-PROJECTION-20261121-20261121-D373F6`. Pinned baseline `25b4265de3afcd0847f22a4fe389b73e6662857a`; comparison only `agent/dg-scene-view-oracle-20261120`.

## Source evidence and decision

**STATIC ORACLE SPECIFICATION; NOT A RUNTIME PASS.** Comparison contract `docs/architecture/scene-view-v1-contract.md:1-9,26-36,40-44` declares the scene interface a proposal, not Rust export; `:28` separates presentation `render_tick` from world and governance revisions. `:34` requires strictly greater `render_tick` and base equality, while `:36` prescribes full snapshot on gaps. The **test fixture's stronger contiguous policy** is `tests/scene_view_contract.rs:221-230`: `tick == bt.checked_add(1)`; `missing-delta.scene:1-6` rejects 12→15. Do not silently equate strict-greater with exact +1; until cumulative coverage is specified adopt exact +1 fail-closed. `tests/scene_view_contract.rs:232-259` clones/stages tiles and updates world/rules/tick only after validation. `:269-289,315-344` checks fixture determinism/error atomicity and accepted edit, not asynchronous scene+DOM transactions. `:35-41` validates overlay IDs/coordinates/counts **only when parsing a snapshot**; delta `:203-259` has no replacement-overlay parser or semantic DOM. The test `Scene` fields `:27-35` include overlays but no DOM bytes, epoch, mount generation, snapshot request token or authority spy. `canonical_bytes:38-47` is a test-local representation, not wire canonicalization or semantic HTML.

Parent review `docs/reviews/scene-view-r4-epoch-projection-fu-20261121.md:7-11,16-32,34-40` requires immutable (scene,DOM,epoch,tick,world,rules,overlay) projection, authenticated B0 and reentrant snapshot fencing. Ancestor `docs/reviews/scene-view-r4-asset-projection-fu.md` specifies loss/restore and stale RAF/decode cleanup, not a production adapter guarantee. `src/world.rs:4-8,30-32` sets 144×20 world bounds; `src/world.rs:691` says hazard pressure is a semantic overlay. No verified production Scene View export or semantic DOM adapter is present in this reviewed baseline: missing export is **unresolved**, not proof that an uninspected external consumer cannot exist.

## Harness model and digest contract

Require a **pure host-only executable harness** with frozen `P=(epoch,mount,subscription,tick,worldRevision,rulesRevision,canonicalSceneBytes,semanticDOMBytes,overlayBytes)` and `H=(SHA256(scene),SHA256(DOM),SHA256(overlays))`. Distinguish derived overlay from world tiles: hazard visibility/pressure, encounters and rules/status text must derive from the **same** coherent rules revision, not a second mutable read. A revision update has one transaction boundary: parse, bounded prevalidate, stage all fields, serialize semantic DOM into temporary immutable bytes, compare generation/epoch/current projection identity, **commit scene+DOM+overlays together**, then notify. On thrown serialization or DOM mount, retain `H_before`, tuple and visible DOM exactly; rollback any staging and request one authenticated snapshot if continuity is doubtful. DOM mutation requires buffered replacement or reversible commit: a mid-DOM append that throws is a failed atomicity proof.

Every rejected event asserts `H_after == H_before` byte-for-byte, revision/tick/epoch unchanged, unchanged DOM node serialized bytes and no staged observable scene. For an accepted event assert `H_after == digest(fully specified P_new)` and no frame can observe mixed revisions. Hash alone must not mask generation provenance: compare full bytes when a digest differs. Rejected graphics callbacks may dispose their own orphan handles but cannot change P/H.

## Deterministic schedules (unexecuted test definitions)

Initial `A/g1/s1:tick12,w2,r1`, `H12`, one matching visible DOM12, unless specified. Capture per-event tuples, full byte digests, authority call count, resync requests and DOM-install attempts. Run reverse tie order for overlapping events; cap scheduler at 1,000 events.

| ID | Explicit event schedule | Required invariant / falsifier |
|---|---|---|
| O01 valid rules-overlay change | A:12→13, w2→w2, r1→r2, full replacement overlays+DOM r2 | one atomic H13; no tile mutation; positive control, spy zero |
| O02 omitted replacement | A:12→13 rules r2 but no overlay replacement or proof of derivation | reject H12, single snapshot request, no r2-only HUD |
| O03 stale overlay | stage A13 rules r2 + overlay tagged r1; DOM r2 prepared | reject H12 and DOM12 unchanged; no mixed revision |
| O04 stage/DOM exception | stage valid A13 overlays; semantic DOM serializer throws mid-list | reject H12, no partial DOM nodes, explicit failure, bounded resync |
| O05 DOM commit exception | serialize DOM13 successfully; test host replacement throws after first mutation | atomic rollback to exact DOM12/H12, else fail oracle |
| O06 u64 tick MAX | install valid A:t18446744073709551615; accept candidate MAX→0 and MAX→MAX | `checked_add(1)` fails; both reject unchanged HMAX; no wrap, panic, guessed B0 |
| O07 world MAX | current wMAX,t12,r1; proposed w0,t13 with changed cell | reject revision rewind and unchanged H12; `saturating_add` cannot authorize rewind |
| O08 cross-epoch ABA | A:t12 gap, unmount g1, remount g2 authenticate B:t0; force queued A13 overlay/DOM callback | B0/HB0 unchanged, old callback zero projection/DOM effects, no B0 sourced from overflow |
| O09 snapshot-throw/reentry | A:12→15 gap, mark q1 pending; requestSnapshot synchronously emits duplicate gap and throws | exactly one request, pending explicit error, H12 unchanged, no recursive retry |
| O10 stale snapshot token | pending q1, deliver snapshot A20 with q0 then valid q1 A20 whose DOM serialization throws, then valid q1 | first two preserve H12; final atomically installs H20 once; no prematurely cleared q1 |
| O11 async stale commit | begin A13 stage; accept coherent A20 snapshot; resume A13 DOM publish | identity/generation recheck rejects A13, retains full H20 |
| O12 negative/positive graphics | force canceled RAF after resize and deliver valid current RAF; inject asset decode completion | stale RAF zero projection effects; valid RAF paints P only; both leave scene+DOM+overlays digest unchanged |
| O13 invalid overlay boundaries | A13 full replacement >5 hazards, >3 encounters, duplicate ID, >96-byte ID, bad global coordinate, unknown material | each distinct case rejects all bytes, bounded parsing; valid 5+3 overlays positive control |
| O14 authority spy negative control | harness intentionally invokes `World::edit` during overlay recompute | spy throws and test fails; ensures zero-call assertion detects a real violation |

In every error case compare actual serialized semantic DOM and canonical scene bytes before/after, not only an in-memory struct equality. Overlay content that legitimately changes with governance revision must update both digest lanes in one observable publication. Repeat O04/O05 with display-side callback order reversed; a visible partial DOM is failure even if scene eventually rolls back.

## Throwing authority spy

Install a fake authority surface exposing **every** reachable mutation boundary as `throw Error("AUTHORITY_MUTATION:"+name)` while atomically incrementing `calls[name]`: game/session action and player move; world edit/fill/place/tile setter/revision increment; governance propose/vote/accept/rule update; federation submit/apply/replay; exploration tick/advance/encounter mutation. Constructor/readonly getters return frozen cloned data; input and hydration are mocked. Assert all `calls[name]===0` in O01–O13 and assert **O14 detects one call**. Hash authoritative game/world/governance/exploration source state before/after; requiring zero calls is stronger than checking only final state. Do not confuse `World::tile` getter with a mutator. Exact runtime API signatures must be enumerated by a future adapter-owning lane before claiming comprehensive spy coverage.

## Static verification and unresolved gates

Read-only commands used: `git status --short`, `git show agent/dg-scene-view-oracle-20261120:docs/architecture/scene-view-v1-contract.md`, `git show agent/dg-scene-view-oracle-20261120:tests/scene_view_contract.rs`, `rg -n 'rules_revision|checked_add|render_tick|overlay|snapshot|SceneView' src tests docs/reviews/scene-view-r4-epoch-projection-fu-20261121.md`. Existing dirty/untracked files preserved. No browser, GPU, npm, network Git, deployment, camera/hardware, cargo or runtime tests exercised. **All O01–O14 are specified, not run.**

Open verification: isolated executable overlay+DOM transactional harness; u64 MAX and snapshot throw/reentry tests; concrete authority-spy adapter signatures; authenticated producer epoch/snapshot lineage; real export/DOM integration and actual runtime passes. Three proposed follow-up lanes must have distinct paths and be verified from their own checkpoints, not dispatch receipts.
