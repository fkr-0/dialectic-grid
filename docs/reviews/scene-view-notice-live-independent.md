# Scene View v1 — independent notice/live-region contract audit

- Task: `DIALECTIC-GRID-DG-SV-SEMANTIC-NOTICE-LIVE-20261120-B-20261120-6700AA`
- Parent: `DIALECTIC-GRID-DG-SCENE-ADAPTER-SEMANTIC-PROJECTION-FIDELITY-20-20261120-99A020`
- Baseline/observed HEAD: `25b4265de3afcd0847f22a4fe389b73e6662857a`.
- Method: HOST-only declaration and candidate-document static inspection. **None of the oracles below was executed against DOM, queue implementation, browser, or assistive technology.** Source and Git remain read-only.

## Evidence and judgment

1. `/home/user/code/arcade-runtime/src/ui.d.ts:6,20,38-40` reexports the queue, Canvas notice draw, and types; it defines no DOM or live-region binding. `src/sprites.d.ts:1-67` exports sprite types and helpers, not an accessibility/notice consumer.
2. `/home/user/code/arcade-runtime/src/index.d.ts:2996-3019` declares four notice kinds, output `id,key,message,title,kind,priority,duration,remaining,sequence,detail` and input `id?,key?,message,title?,kind?,priority?,duration?,dedupe?,detail?`. The type **does not define** the key equivalence relation, default generation, dedupe horizon, replacement policy, priority tie-breaking, eviction, starvation guarantees, or mandatory delivery.
3. `index.d.ts:3020-3037` declares optional capacity/default duration/event bus and `push/current/step/dismiss/clear/snapshot`. `push` returns a notice even though admission/eviction outcomes are not exposed; `snapshot.notices` is not an event log. A finite display queue cannot itself guarantee lossless critical-event announcements. There is no typed acknowledgment, durable critical journal, queue overflow signal, cancellation token, event bus subscription lifetime, or ARIA method.
4. `index.d.ts:3039-3061` renders a notice to Canvas and returns layout, not semantic DOM. Canvas appearance, queue progression via `step(delta)`, and speech announcement are three separate clocks/consumers.
5. Candidate contract `git show agent/dg-scene-view-oracle-20261120:docs/architecture/scene-view-v1-contract.md:28,34-36` specifies producer-local monotone render tick and transactional installation, rejects gaps and partial deltas. `:42-44` requires a semantic mirror, announcements and teardown, but is explicitly proposed rather than implemented (`:3,53`). Prior hypothesis `docs/reviews/scene-view-semantic-projection-fidelity.md:16-20,34-37` likewise proposes, not verifies, notice behavior.
6. **Critical distinction:** `priority` is only a number, `kind='danger'` only a label, and `dedupe` only an optional Boolean. None establishes a severity-to-priority map, a lossless critical path, live-region politeness, screen-reader actual speech, or announcement ordering. Any specific algorithm would be conjecture.

## Proposed adapter policy (not Arcade Runtime's declared guarantee)

- Derive canonical event identity from accepted scene `(epoch, eventId)`, not from `message` or `render_tick`; require producer-stable IDs. Use separate keys for display dedupe and live announcement coalescing, with explicit bounded time/commit windows and a never-coalesce distinct critical-event rule.
- Commit scene and semantic text atomically before enqueueing version-tagged announcements. Rejected/duplicate/stale versions must not speak as accepted gameplay; an independent synchronization error may announce once with its own diagnostic identity. A render-only tick must not retrigger event speech.
- Maintain a persistent, accessible event/status log independent of the limited visual queue. Preserve each distinct critical event there even at overflow; fail visibly on any log backpressure instead of silently dropping. Define bounded queue policy for noncritical notices, priority stable ordering, and fairness for delayed lower-priority items. Do not infer delivery from `push` return.
- Map noncritical information to a polite live region and urgent distinct errors to an assertive region with careful interruption policy. An `aria-live` attribute proves an attempted announcement, never actual AT speech. Coalesce repeated same-event updates; do not repeatedly rewrite identical live-region text just to force speech. Announce via separate, deterministic event sequencing after the accepted semantic projection.
- On generation teardown, unsubscribe event sources, invalidate queued callbacks and scheduled DOM writes, clear/retire only the old generation's live announcer, and retain semantic historical log according to session policy. A new mount must never replay old events merely because its live-region node is new.

## Static falsification oracle — 15 cases

All entries are **required outcomes for a future fixture**, not observed passes. Let accepted scene be `epoch=A,tick=12`, event IDs `w1,c1,c2`, queue capacity 2 unless noted, and mount generation `g1`.

| # | Input / perturbation | Expected adapter observation; failure mode to reject |
|---|---|---|
| 1 | `w1` emitted 3 times at A/t12 before one paint | One announcement for the same canonical event in one coalescing window; persistent status remains readable, no three speech bursts. |
| 2 | Two different warning IDs with identical message and key | Both remain distinct in event log; text/key-only dedupe must not erase identity. |
| 3 | Same ID/key but changed critical content | Revision of the existing event is retained and policy explicitly decides whether material escalation announces; no silent stale content. |
| 4 | `w1,c1,w1` with c1 critical | c1 appears once in persistent log and critical announcement stream, irrespective of warning dedupe. |
| 5 | `c1,c2,c1`, capacity 2 | Both distinct critical IDs survive queue saturation in independent lossless event log; repeated c1 may coalesce, c2 never disappears. |
| 6 | Three equal-priority events | Deterministic stable ordering by accepted event sequence; no nondeterministic speech reordering. |
| 7 | Low-priority `w1` then flood of higher-priority noncritical events | Define finite fairness/expiry behavior; expiry cannot erase historical status or produce phantom speech. |
| 8 | Queue capacity 0, 1, huge, negative, fractional, NaN | Adapter validates/bounds configuration before use; no reliance on unspecified queue constructor normalization. |
| 9 | `duration=0`, negative, NaN, infinity; `step(-1)` or huge delta | Validate presentation durations/deltas; no assumption declarations guarantee clamping or non-loss. |
| 10 | Same payload at A/t12 then A/t13 render-only update | No re-announcement solely due to increasing render tick; semantic state is version-consistent. |
| 11 | A/t12 then rejected t14 gap or invalid before-material | Leave accepted semantic state at t12; gameplay notice from rejected t14 never speaks; one independently keyed sync diagnostic is permitted. |
| 12 | Stale t11 arrives after t12 | No rollback and no stale speech; event identity remains scoped to accepted epoch. |
| 13 | A/t12 replaced by epoch B/t1 with reused event ID `c1` | Epoch scopes identity; real B event can announce once without colliding with A's dedupe cache. |
| 14 | Multiple notices in one accepted commit, warning + distinct danger | Persistent log contains both; danger isn't sacrificed by Canvas single-current display. Test polite/assertive region mapping separately. |
| 15 | Unmount g1 with pending event-bus callback, microtask, timeout and live update; mount g2 | No g1 mutation/announcement after teardown; g2 announces only newly accepted g2 events, with no automatic replay of old queue snapshot. |

## Reproducible HOST-only inspection and observed output

Run individually from `/home/user/code/dialectic-grid`:

```sh
git rev-parse HEAD
git status --short
git show agent/dg-scene-view-oracle-20261120:docs/architecture/scene-view-v1-contract.md | nl -ba | sed -n '28,55p'
nl -ba /home/user/code/arcade-runtime/src/ui.d.ts | sed -n '1,47p'
nl -ba /home/user/code/arcade-runtime/src/sprites.d.ts | sed -n '1,67p'
nl -ba /home/user/code/arcade-runtime/src/index.d.ts | sed -n '2996,3061p'
sed -n '1,115p' docs/reviews/scene-view-semantic-projection-fidelity.md
```

Observed `git rev-parse HEAD`: `25b4265de3afcd0847f22a4fe389b73e6662857a`. Pre-existing `git status --short` output: `?? agent-prompts/`, `?? bridge.yml`, `?? docs/release-review/`, `?? docs/reviews/`, `?? prompts/`. The declaration excerpt gives `dedupe?: boolean` at 3017, `capacity?: number` at 3021, queue methods at 3026-3036, and Canvas drawing at 3039-3061. No runtime assertion, computed result, or accessibility-tree observation was performed.

## Separate follow-up ownership (no source writes authorized here)

1. **Identity/dedupe edge cases:** compare explicit queue implementation behavior, stable identity and duplicate/updated events under adversarial sequences, with evidence; no promise of AT speech from unit tests.
2. **Capacity/critical-event loss:** investigate priority/eviction and overflow under full capacity, specify lossless journal and backpressure seam; read-only static fixture matrix.
3. **Version/live-region/unmount:** independently challenge tick/epoch and generation fencing, coalescing and live-region DOM semantics; source contract plus separate browser/AT qualification only under future authorization.

## Scope and confidence

High confidence in the **absence of typed guarantees** from these declarations and the candidate's proposed status. No claim that the underlying JavaScript queue lacks dedupe or priority behavior: its implementation was not executed or inspected for this review. Likewise, a future DOM accessibility test and screen-reader/manual qualification are required to establish actual announcement usability.
