# Room provenance and identity oracle

**Date:** 2026-11-20  
**Repository baseline:** `25b4265de3afcd0847f22a4fe389b73e6662857a`  
**Branch:** `agent/dg-room-identity-oracle-20261120`  
**Scope:** independent Node-only tests and this integration report; no multiplayer/browser source edits.

## Executive result

The browser grid's SHA-256 audit chain provides strong integrity and deterministic replay for the document history it actually contains. It does **not** authenticate room actors, bind a transport connection to a roster identity, or establish that a replay-valid room snapshot is the newest snapshot.

The oracle demonstrates two concrete integration defects:

1. **Actor impersonation:** any sender that can deliver a syntactically valid operation naming an admitted participant's actorId can cause that participant's operation to be accepted. The operation carries no signature or credential, and the controller receives application messages without authenticated sender metadata.
2. **Out-of-band topology mutation:** `CollaborativeGrid.workspace` exposes the mutable `GridWorkspace`. Calling `resize` changes the live collaboration workspace but does not append a multiplayer operation or change the exported base document. Reconstructing the exported room state silently returns the old dimensions.

A third freshness gap is visible in the controller: a targeted, replay-valid state message replaces the client's current collaboration without an epoch/generation/head freshness comparison. The test proves old state remains replay-valid; source inspection shows the controller accepts it as a replacement.

These are not claims that all multiplayer protections are absent. Wrong-session operations, unadmitted actors, spectator edits, malformed operations, invalid base-document provenance, and invalid audit chains are rejected. Rejected operation replay is rolled back without changing the grid or audit chain.

## Evidence matrix

| Surface | Result | Evidence |
|---|---|---|
| Actor ID syntax and operation shape | Supported validation | `web/multiplayer.mjs:126-178` |
| Operation session binding | Supported | `web/multiplayer.mjs:128-136`; wrong-session test |
| Roster admission collision | Supported at host roster | `web/multiplayer.mjs:341-352`; collision test |
| Actor authentication / sender binding | **Missing** | ActorId is a payload field; `receiveOperation` accepts it after syntactic/session checks (`395-413)); controller ingress has no sender principal (`799-837)) |
| Spectator mutation | Supported by deterministic replay checks | `web/multiplayer.mjs:354-358, 428-440`; atomic rejection test |
| Duplicate operation ID | First payload wins; later same-ID payload silently ignored | `web/multiplayer.mjs:395-400`; conflicting duplicate test |
| Conflicting same-ID operation | **Not surfaced as a conflict** | Duplicate branch returns false without comparing canonical payload; test confirms state unchanged and original retained |
| Lamport delivery convergence | Supported for tested valid concurrent operations | `compareOperations` sorts by clock, actorId, sequence, id (`101-107)); two delivery orders produce identical grid, audit records and chain tip |
| Rejected operation atomicity | Supported | `web/multiplayer.mjs:402-408`; unknown-actor and spectator tests compare snapshot, provenance and chain tip |
| Reconnect freshness | **Missing epoch/freshness proof** | `fromState` validates and rebuilds supplied state (`251-272)); controller replaces collaboration on any targeted replay-valid state (`818-829)) |
| Room topology lock | **Missing** | Mutable workspace getter (`286-288)); state export persists baseDocument + operations (`316-325)); direct resize is absent from exported room history |
| Imported base document | Supported replay verification | `GridWorkspace.importDocument` verifies audit chain and replay parity in `web/core.mjs`; tampered base-document test fails closed |

The documentation already accurately states the trust boundary: actor IDs are bounded session identifiers, not signatures, and multiplayer is not user authentication (`docs/MULTIPLAYER.md:40-44`).

## Adversarial oracle

New file: `tests/web_room_provenance_identity_oracle.mjs` (10 tests).

- actor-ID impersonation using a forged operation for an admitted participant;
- host roster collision rejection contrasted with accepted payload impersonation;
- wrong-session rejection and unchanged state;
- spectator mutation rejection and unchanged state;
- duplicate operation ID with conflicting payload is ignored, not reconciled;
- two valid concurrent edits delivered in opposite orders produce identical replay and SHA-256 chain;
- invalid unadmitted-actor input is removed after rebuild failure;
- stale but valid state reconstruction remains possible;
- direct mutable workspace resize is absent from exported/reconstructed room state;
- tampered imported base document fails provenance replay.

### Commands and exit codes

| Command | Exit | Result |
|---|---:|---|
| `node --test tests/web_room_provenance_identity_oracle.mjs` | 0 | 10 passed, 0 failed |
| `node --test tests/web_core.mjs` | 0 | 24 passed, 0 failed |

The oracle initially exposed a fixture expectation error: the setup had two host member-join operations before the concurrent edits. The assertion was corrected to include the full operation history; the rerun above passed. No production source was changed.

## Candidate trust-boundary repair

Treat actorId as a display/routing key only. A trusted host or authenticated relay should bind a connection principal to a room epoch and admitted actor; reject operations whose authenticated principal does not match the operation actor. If relays cannot be trusted, use signed operation envelopes with a key bound to host-issued membership credentials, session/epoch binding, canonical operation digest, sequence/replay checks and revocation semantics. A plain random actorId, PeerJS metadata field, WebSocket frame field, or join-request body is not proof.

For reconnect, add a host-issued monotonically increasing room epoch/generation and canonical history head digest. A client should reject lower generations and detect same-generation divergent heads; reconnect should negotiate a snapshot plus a well-defined operation suffix rather than replace state solely because targetActorId matches. Keep replay verification as a separate integrity condition.

For topology, stop exposing a mutable GridWorkspace as the room's public workspace. Prefer a read-only snapshot facade and explicit room-owned mutation methods. Either model topology changes as validated multiplayer operations or explicitly freeze dimensions for a room and reject all resize attempts. Ensure exported state and the live workspace cannot diverge.

## Minimal 0.4.0 integration seam

No source change is proposed by this lane because lanes 05/06/08 own web implementation edits. For 0.4.0, preserve the documented non-authentication warning and avoid presenting actorId as verified identity. The most urgent correctness seam is to make the room workspace read-only or explicitly topology-locked, because the current public getter permits live state that cannot be reconstructed from exported multiplayer state. Identity authorization and reconnect epochs should be classified as later features unless another lane proves they already exist. The existing import replay and deterministic ordering guarantees can remain the foundation.

## Follow-up campaign

Three narrowly owned prompts are preserved as executable files:

- `prompts/2026-11-20-room-actor-transport-auth-binding.md` — transport principal / actor binding and impersonation.
- `prompts/2026-11-20-room-reconnect-epoch-freshness.md` — stale snapshot and epoch freshness.
- `prompts/2026-11-20-room-topology-encapsulation.md` — mutable workspace / topology encapsulation.

**Dispatch blocker:** the connected projmgrauth tool surface in this session exposes `ocp_prompt_catalog` for read/search, `ocp_task_create` for tasks referencing an existing promptId, and lifecycle transitions; it does not expose a canonical catalog-prompt create/publish operation or `ocp_task_dispatch`. The only canonical catalog API returned is read-only. Creating tasks with invented prompt IDs or shelling out to `chatgpt-ops` would bypass the required canonical prompt publication/dispatch contract, so no dispatch was attempted. The three complete prompt files are preserved for the operator to publish and dispatch through canonical chatgpt-ops when that capability is available. This is an interface-capability blocker, not a claim of fleet-capacity exhaustion.

## Provenance and ownership

- Live source HEAD at start: `25b4265de3afcd0847f22a4fe389b73e6662857a`.
- Isolated branch: `agent/dg-room-identity-oracle-20261120`.
- Artifact commit (all five deliverable files): `2267b7b208bf80758a3136582969500064d95392`; the final checkpoint records the final branch HEAD after this report records the artifact commit.
- Source checkout contained pre-existing untracked `agent-prompts/`, `bridge.yml`, `docs/reviews/`, and `prompts/`; this lane did not modify the original checkout. Work was performed in the isolated managed worktree.
- Changed paths in this branch are limited to this oracle, this report, and the three fallback follow-up prompt files.
- No web implementation source, existing test, release workflow, or shared main file was edited.
- No external PeerJS signaling, live room join, browser mutation, tag, push, or deploy was performed.
