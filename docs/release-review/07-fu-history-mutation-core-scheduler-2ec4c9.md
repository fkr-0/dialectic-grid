# DG07 Core Scheduler: real GridWorkspace settlement evidence

- OCP task: `DIALECTIC-GRID-20261121-DG07-MUTATION-GAP-CORE-SCHEDULER-2EC4C9-20261121-5DFA4E`
- Dispatch attempt: `ce07ea414a5c445d94f09dd5dee6adbd`
- Parent: `DIALECTIC-GRID-DG07-HISTORY-ASYNC-RACE-4C97C1-A-MUTATION-GAP-20261121-2EC4C9`
- Host-only worktree: `/home/user/.ws-bridge/worktrees/dg07-core-scheduler-5dfa4e`
- Baseline: `25b4265de3afcd0847f22a4fe389b73e6662857a`
- Candidate: `7f07e440acdb1cd5dc9b975ec1f69b23424e27e5`
- Both `web/core.mjs` blob SHA256: `aed52097088807db32a573003df0bc26e057a8caef068c64059b5efbe567d313` (observed via `git show SHA:web/core.mjs | sha256sum`)
- Harness SHA256: `9bf1a863ef63361e1ac7257564b3841a5317f2a91b6c1e4fb2cb69013eb4259f`

## Source mechanics (both pinned commits)

- `web/core.mjs:79-84`: SHA256 awaits `globalThis.crypto.subtle.digest`.
- `web/core.mjs:128-148`: `AuditTrail.append` captures `#records.length + 1`, `chainTip` before awaiting digest; pushes only after await. No serialization or reservation.
- `web/core.mjs:220-233`: `editCell` captures before/baseRevision/nextRevision before awaiting append; applies cell and revision afterwards.
- `web/core.mjs:236-255`: `resize` captures `next` from old grid, awaits append and then replaces the grid.
- `web/core.mjs:258-266`: `verify` compares replayed provenance to live grid; `exportDocument` invokes verification.

## Deterministic test evidence

Exact command from worktree:

    node --experimental-vm-modules --test tests/07-fu-history-mutation-core-scheduler-5dfa4e.mjs

Observed: 20 tests passed; 0 failed; 0 skipped. Nine distinct scenarios per SHA plus two parent suite summaries. The harness loads the actual pinned source via `git show` into `vm.SourceTextModule`, substitutes only `crypto.subtle.digest` with controlled Promise gates, and resolves actual SHA-256 bytes computed by Node crypto.

| Interleaving | Observed on baseline and candidate |
| --- | --- |
| edit digest pending | snapshot revision 0; provenance length 1 |
| resize digest pending | original column count 1 |
| two edits settle A then B | both use baseRevision 0; live revision 1; provenance length 3 |
| two edits settle B then A | final cell A despite B resolving first |
| edit settles, then resize | edit A lost when captured pre-edit resized grid replaces it; revision 1 |
| resize settles, then edit | columns 2 retained; revision still 1 |
| no-op edit | returns false without additional digest |
| no-op resize | returns false without additional digest |
| digest rejection | promise rejects; revision and audit length unchanged |

These are **observations**, not hypothetical schedules. The source-derived inference is that simultaneous appends can generate duplicate sequence numbers/previous hashes, leading to unverifiable audit history; this harness does not invoke `verify()` after conflicting appends. That is separate follow-up ownership.

## Recommendations

1. Serialize all mutators on one per-workspace queue or mutex encompassing read-state, append, and write-state; merely serializing digest completion is insufficient if base revisions were captured earlier.
2. Ensure failed audit append rejects without state writes, and retain a retry strategy that recomputes state from the latest revision.
3. Add deterministic reverse-resolution and cross-mutation tests to core regression suite; require `verify()` and `exportDocument()` in independent integration assertions.
4. Document UI continuation semantics separately from core audit settlement; this harness proves core ordering only.

## Canonical operator follow-ups

Three distinct prompt files were created; each includes the full recursive delegation and campaign contract:

- `prompts/dg07-core-scheduler-audit-collision-5dfa4e.md`
- `prompts/dg07-core-scheduler-mutation-serialization-5dfa4e.md`
- `prompts/dg07-core-scheduler-failure-recovery-5dfa4e.md`

Attempted exact dispatch:

    chatgpt-ops run prompts/dg07-core-scheduler-audit-collision-5dfa4e.md prompts/dg07-core-scheduler-mutation-serialization-5dfa4e.md prompts/dg07-core-scheduler-failure-recovery-5dfa4e.md --project dialectic-grid --priority 80

Observed exit 1. Canonical task IDs were allocated, but delivery **failed closed** for all three: ABC RPC reports one required safe target removal in fleet windows `chatgpt/1` or `chatgpt/0`, and zero proven recyclable non-active targets. No browser/ABC recovery or destructive cleanup was attempted. Task identities are deduplicated by the operator; inspect them before any later send/retry. This is not evidence of completion or delivery.

No production source modification, browser, GPU, npm, device, CI, deployment or push.
