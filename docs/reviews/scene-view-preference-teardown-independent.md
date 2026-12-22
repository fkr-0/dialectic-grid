# Independent Scene View preference and teardown review

OCP: `DIALECTIC-GRID-DG-SV-SEMANTIC-PREF-TEARDOWN-20261120-C-20261120-19BC8D`
Parent: `DIALECTIC-GRID-DG-SCENE-ADAPTER-SEMANTIC-PROJECTION-FIDELITY-20-20261120-99A020`
Baseline: `25b4265de3afcd0847f22a4fe389b73e6662857a`. Candidate: `agent/dg-scene-view-oracle-20261120`.

**Verdict:** declarations supply a preference helper, focus/notice primitives and Canvas rendering, but do not establish validation, persistence, semantic accessibility, or teardown safety. The 16 cases below are **proposed static oracles**, not passing runtime tests. Original source is read-only.

## Independent evidence

- `/home/user/code/arcade-runtime/src/ui.d.ts:5-9,14-24,32-47` reexports preferences, notice/focus navigation and Canvas helpers. The exact signature at `/home/user/code/arcade-runtime/src/index.d.ts:2810-2815` accepts optional `reducedMotion`, `highContrast`, `captions`, `screenReader` booleans and `textScale?:number`; `set(Record<string,unknown>)`, generic snapshot and `motion(duration)` **do not declare** key filtering, finite/range checks, media-query or DOM propagation, subscription teardown, or RAF cancellation.
- `index.d.ts:2825-2828` declares storage adapters separately, not an automatic preference persistence link. `index.d.ts:2771-2791` declares persistence *feedback*, not preference saving. No cross-reload, storage availability or restore-order guarantee follows.
- `index.d.ts:2759-2769` Canvas theme functions take an optional theme, not preferences; `/home/user/code/arcade-runtime/src/sprites.d.ts:1-67` exports Canvas/sprite geometry, not semantic labels. A Canvas pixel is not an ARIA node. `index.d.ts:2794-2803` focus navigator has no DOM binding/dispose method. `index.d.ts:2996-3037` notice queue has key/dedupe/priority and events but neither live-region announcement nor subscriber lifecycle guarantee.
- Candidate `docs/architecture/scene-view-v1-contract.md:3,53` (read via `git show agent/dg-scene-view-oracle-20261120:...`) explicitly labels this a proposal, not a production adapter; `:18-28` defines 144×20 global world, ≤48 viewport and local render tick; `:34-36` mandates transactional acceptance/gap resync; `:42-44` calls for accessible semantic mirror and loss/resize/unmount cleanup. These are obligations, **not evidence of implementation**.
- Prior `docs/reviews/scene-view-semantic-projection-fidelity.md:4,15-20,22-24,37-38` is a hypothesis and its twelve example cases are unexecuted. Neither declaration inspection nor this review measures real contrast ratio, screen-reader speech, caption accuracy, keyboard accessibility or race execution.

## Sixteen acceptance oracles — unexecuted

Fixture `S=(generation g1, render_tick 12, world_revision 2, rules_revision 1)`; g2 denotes remount. Each expected behavior requires a future implementation/test.

| Case | Stimulus | Required behavior | Evidence |
|---|---|---|---|
| P01 | `reducedMotion: false→true` | Disable optional Canvas/DOM effects; keep status and gameplay ticks intact | `index.d.ts:2810-2815`; candidate :28,43-44 |
| P02 | reduced motion, accepted t13 hazard change | Fresh readable hazard state; no motion required for discoverability | candidate :24,28,43 |
| P03 | `highContrast:true` | Readable warnings/focus/text in Canvas and DOM; actual contrast ratio needs separate computed-style/AT tests | `index.d.ts:2759-2769,2810` |
| P04 | screenReader on, canvas context lost | Semantic full status/player/hazards still navigable; no Canvas dependency | candidate :22-25,43-44 |
| P05 | screenReader rapid on/off/on | No orphan/duplicate live region, stale focus or announcements | `index.d.ts:2794-2803,2810-2815` |
| P06 | captions true, non-text audio warning | Equivalent complete textual cue and appropriate temporal update | `index.d.ts:2810`; candidate :43 |
| P07 | captions false | Hide optional caption overlay without removing essential status warning | candidate :24,43 |
| P08 | `textScale=1.5`, narrow viewport | Reflow Canvas and DOM while retaining complete semantic labels and focus order | `index.d.ts:2793,2810,2910-2940` |
| P09 | `textScale=0,-1,NaN,±Infinity` | Reject or safe documented fallback before CSS/layout, never zero/infinite text geometry | `index.d.ts:2810-2813`; no declared range |
| P10 | `textScale=1e9` or `Number.MIN_VALUE` | Document finite usable bounds, clamp/reject deterministically; do not invent a bound from declarations | same |
| P11 | `set({textScale:"large", screenReader:"yes", unknown:true})` | Defined unknown-key and wrong-type policy; no unsafe propagation | `index.d.ts:2812-2813` |
| P12 | storage throws/denies or absent after remount | Defined default/restore result, no crash, do not claim persistent preference | `index.d.ts:2810-2815,2825-2828` |
| P13 | g1 RAF/resize/preference/notice queued, g1 disposed then g2 mounts | Every g1 callback inert; no g2 paint/DOM/focus/live mutation | candidate :34-36,43-44 |
| P14 | g1 context loss, late async restore after g2 | Old snapshot never installed; g2 remains text-readable and resyncs coherently | candidate :34-36,44 |
| P15 | invalid t14 delta plus preference toggle | Keep entire S/t12 scene atomically, allow styling-only update without accepting t14 | candidate :30,34-36 |
| P16 | duplicate warnings and critical notice across teardown | Preserve critical semantic status, generation-fence live announcements, no g1 replay to g2 | `index.d.ts:2996-3037`; candidate :43-44 |

## Acceptance gates

1. Validate preferences into one immutable preference revision: explicitly choose bounded finite `textScale`, unknown-key/type policy, OS-preference precedence, persistence failure behavior. Type declarations do **not** supply those policies.
2. Consume one accepted coherent scene version for Canvas and text/ARIA mirror; distinguish preference-only re-render from authoritative scene tick. Captions, announcement dedupe and focus need independent behavioral tests.
3. Fence all callbacks and late resync by owner generation *before side effects*; cancel RAF and subscriptions, release contexts, keep accessible fallback. Test double-dispose, context-loss, resize, hidden-tab, late rehydrate.
4. Do not turn a render tick, preference change, or displayed rules revision into gameplay authority (candidate :26-28,34-36).

## Reproducible HOST-only inspection and actual observations

```sh
git rev-parse HEAD
git status --short
git show agent/dg-scene-view-oracle-20261120:docs/architecture/scene-view-v1-contract.md | nl -ba
nl -ba docs/reviews/scene-view-semantic-projection-fidelity.md
nl -ba /home/user/code/arcade-runtime/src/ui.d.ts
nl -ba /home/user/code/arcade-runtime/src/sprites.d.ts
nl -ba /home/user/code/arcade-runtime/src/index.d.ts | sed -n '2750,2830p;2990,3070p'
```

Observed (all exit 0): `git rev-parse HEAD` → `25b4265de3afcd0847f22a4fe389b73e6662857a`; before report write `git status --short` → five pre-existing untracked directory entries `agent-prompts/`, `bridge.yml`, `docs/release-review/`, `docs/reviews/`, `prompts/`. Candidate `git show` showed 53 lines with :3 proposed-only, :34-36 atomicity and :43-44 accessibility/teardown. `ui.d.ts` showed preference exports :5-9, `sprites.d.ts` Canvas draws :59-61, and `index.d.ts` loose preferences :2810-2815 and notices :2996-3037. None of P01–P16 was executed as a test.

## Three nonoverlapping follow-ups

- Preference normalization and hostile storage: static spec and future property-test matrix with invalid textScale, media-query precedence, persistence errors.
- Teardown race lifecycle: enumerate g1/g2 context loss, resize, stale subscriptions and double disposal, plus future deterministic fault injection.
- Caption/screen-reader/contrast semantics: static proof boundaries and explicit browser/AT acceptance criteria without pretending host declarations prove accessibility.

Each follow-up needs distinct ownership, a separately named report, exact file:line evidence, HOST-only static commands, its own canonical task/checkpoint and the full original recursive delegation contract. A dispatch receipt is not completion.
