# Scene View preferences: invalid values, OS precedence and persistence failures

- OCP: `DIALECTIC-GRID-20261120-DG-SV-PREF-INVALID-PERSISTENCE-FU-19BC8-20261120-4312AC`
- Follow-up: `DG-SV-PREF-INVALID-PERSISTENCE-FU-20261120-19BC8D-A`
- Parent: `DIALECTIC-GRID-DG-SV-SEMANTIC-PREF-TEARDOWN-20261120-C-20261120-19BC8D`
- Baseline: `25b4265de3afcd0847f22a4fe389b73e6662857a`; candidate: `agent/dg-scene-view-oracle-20261120`.
- Method: HOST-only static inspection, **no executable preference tests, browser, assistive technology, GPU or production tests**. Expected behaviors below are **proposed adapter acceptance oracles**, not observed Runtime behavior.

## Verified boundaries

1. The helper is re-exported by `/home/user/code/arcade-runtime/src/ui.d.ts:5`. `/home/user/code/arcade-runtime/src/index.d.ts:2810-2815` accepts a typed initial object with boolean preferences and `textScale?: number`; `set(patch: Record<string,unknown>)` is deliberately broader. Neither signature specifies finite checks, defaults, min/max, unknown-key policy, atomic validation, durable persistence, or an OS media-query precedence rule. The shape of the `snapshot()` is generic. This is a **declaration fact**, not an assertion that the underlying JS currently fails validation.
2. `index.d.ts:2825-2828` exposes storage adapter methods `getItem`, `setItem`, optional `removeItem` and separately a browser adapter. It does **not** attach storage to `createAccessibilityPreferences`, expose a persistence key/version, or prescribe catching `SecurityError`/quota errors. `index.d.ts:2771-2791` is feedback event plumbing, not a promise of preference persistence.
3. `index.d.ts:2759-2769` declares Canvas draw helpers with an optional theme; `ui.d.ts:14-24` reexports Canvas functions; `sprites.d.ts:47-67` exposes Canvas sprite drawing. These do **not** prove semantic DOM, ARIA, contrast ratios or keyboard/screen-reader accessibility. `index.d.ts:2794-2803` provides a focus navigator, with no DOM binding/disposal declaration; `index.d.ts:2996-3037` provides a notice queue, with no live-region guarantee.
4. The candidate `docs/architecture/scene-view-v1-contract.md:3,53` explicitly disclaims production status. Its `:22-28` separates viewport and render tick from gameplay authority, `:34-36` demands transactional delta handling, `:43` calls for a semantic mirror and OS-friendly presentation, and `:44` demands cleanup on context loss/resize/suspension/unmount. Those are **proposed adapter obligations**, not tested functionality.
5. `docs/reviews/scene-view-preference-teardown-independent.md:7,31-35,40-45` is the parent review's **hypothesis**, not independent runtime proof.

## Falsification matrix — 18 unexecuted static oracles

All cases start from coherent scene `g1/t12/worldRev2/rulesRev1`, preference revision `p0`, and a designated fallback `textScale=1` **only as a proposed test fixture**; no actual fallback or permitted range can be inferred from the API. For invalid values, the adapter must choose and document **reject without mutation** or **normalize to one safe finite positive bounded value**. A test should assert which choice was implemented and that it is stable across reload. No browser test is claimed.

| ID | Hostile input / sequence | Falsifiable future adapter requirement | Evidence |
|---|---|---|---|
| V01 | `set({textScale: NaN})` | No NaN enters stored/snapshot/CSS/Canvas geometry; no partial preference revision | `index.d.ts:2810-2813` |
| V02 | `set({textScale: Infinity})` | Reject or finite-bound normalization; no infinite layout measurement | `index.d.ts:2810-2813,2823` |
| V03 | `set({textScale: -Infinity})` | Deterministic invalid-input policy; no negative/infinite font size | `index.d.ts:2810-2813` |
| V04 | `set({textScale: 0})` | Essential readable text remains visible with positive effective scale | `index.d.ts:2810-2813`; candidate `:43` |
| V05 | `set({textScale: -1})` | Negative scale rejected/normalized; no mirrored or vanished text | `index.d.ts:2810-2813` |
| V06 | `set({textScale: 1e300})` | Finite but pathological magnitude bounded; no geometry overflow/hang | `index.d.ts:2810-2813,2793` |
| V07 | `set({textScale: Number.MIN_VALUE})` | Subnormal positive remains readable by bound/rejection | `index.d.ts:2810-2813`; candidate `:43` |
| V08 | `set({textScale: 'large'})` | Wrong type rejected/normalized before render; generic patch is not type safety | `index.d.ts:2810-2813` |
| V09 | `set({screenReader: 'yes', captions: 1})` | Boolean policy explicit; no truthiness coercion unless documented | `index.d.ts:2810-2813` |
| V10 | `set({surprise: true, __proto__: null})` plus explicit own `surprise` key | Unknown/prototype-like keys ignored or rejected; no prototype mutation/persistence pollution | `index.d.ts:2812-2813` |
| V11 | `set({textScale: NaN, captions: true})` | Document all-or-nothing vs keywise normalization; no silently half-applied unversioned state | `index.d.ts:2812-2813`; candidate `:34-36` (scene atomicity only) |
| V12 | OS `prefers-reduced-motion: reduce` with explicit `reducedMotion:false` | Specify whether OS is floor, initial default or lower priority; `motion(duration)` consistent; never advance scene tick | `index.d.ts:2810-2815`; candidate `:28,44` |
| V13 | OS contrast preference true, explicit `highContrast:false`, then OS changes live | Define per-setting precedence and observation lifecycle; no claim that helper listens to OS | `index.d.ts:2810-2815`; candidate `:43-44` |
| V14 | OS motion toggles after manual preference saved and g1 unmounted | Remount resolves same precedence without stale g1 listener/repaint | `index.d.ts:2810-2815`; candidate `:44` |
| V15 | `getItem` throws `SecurityError` on initial mount | Nonfatal documented fallback, no g1 scene corruption; storage availability independently reported | `index.d.ts:2825-2828`; candidate `:34-36,44` |
| V16 | `setItem` throws quota/denial after successful user toggle | Current in-memory choice and persistence-failure signal have specified semantics; do not claim saved | `index.d.ts:2771-2791,2825-2828` |
| V17 | Stored JSON is malformed, schema-stale or `textScale: Infinity`-equivalent / wrong typed | Validate restored data through same canonical policy before exposing it; do not trust persisted bytes | `index.d.ts:2810-2813,2825-2828` |
| V18 | Save success g1 → storage disappears → remount g2 → storage restored later | Specify default vs last-known preference and whether late storage restoration can rehydrate; no stale g1 overwrite | `index.d.ts:2810-2815,2825-2828`; candidate `:44` |

The candidate's atomic delta rules at `:34-36` apply to **scene transactions**, not automatically to preference `set()`; applying them to preferences above is a *new proposed adapter design criterion*. Likewise, no minimum/maximum scale, storage format, precedence hierarchy, media-query observer or accessibility conformance level is established by these declarations.

## Proposed future acceptance protocol (not run)

1. Normalize to a documented immutable preference snapshot with a monotone local preference revision independent of `render_tick`; explicitly define min/max and reject-vs-clamp policy. All initial, patch and persisted inputs must traverse the same validator (`index.d.ts:2810-2815`; candidate `:28`).
2. Test a matrix of system-preference defaults, explicit user overrides, live OS changes and g1→g2 remounts; specify precedence *for each setting* and listener disposal. Keep gameplay and federated authority unaffected (candidate `:26-28,43-44`).
3. Fault-inject storage unavailable, denied read, denied write, partial/invalid saved bytes, schema mismatch and remount; capture state, notifications and persistence claims, never infer success from UI update (`index.d.ts:2771-2791,2825-2828`).
4. Separately test real DOM semantic mirror, screen-reader speech, keyboard focus, caption equivalence and contrast against measured rendered output; declarations and this review cannot certify them (`index.d.ts:2794-2803,2996-3037`; candidate `:43`).

## Reproducible HOST-only commands and observed outputs

Commands were run with authenticated Workspace Bridge in `/home/user/code/dialectic-grid`, no network or test runner:

```sh
git rev-parse HEAD
git status --short -- docs/reviews/scene-view-preference-validation-fu.md
git show agent/dg-scene-view-oracle-20261120:docs/architecture/scene-view-v1-contract.md | nl -ba
nl -ba docs/reviews/scene-view-preference-teardown-independent.md
nl -ba /home/user/code/arcade-runtime/src/ui.d.ts
nl -ba /home/user/code/arcade-runtime/src/sprites.d.ts
nl -ba /home/user/code/arcade-runtime/src/index.d.ts | sed -n '2755,2835p;2990,3045p'
```

Observed exit statuses for all seven commands: `0`. Exact selected stdout: `git rev-parse HEAD` → `25b4265de3afcd0847f22a4fe389b73e6662857a`; pre-write path-specific `git status` → empty stdout. Candidate `git show | nl -ba` → lines 1–53, with line 3 `Status: **proposed contract and fixture oracle**` and line 44 `Both must tolerate context loss, resize, tab suspension and unmount`. `ui.d.ts:5` → `createAccessibilityPreferences,`; `sprites.d.ts:59-61` → Canvas drawing export names; `index.d.ts:2812` → `set(patch: Record<string, unknown>, reason?: string): Readonly<Record<string, unknown>>;`; `index.d.ts:2825` → `ArcadeStorageAdapter` with `getItem` and `setItem`. The initial whole-worktree `git status --short` showed pre-existing untracked `agent-prompts/`, `bridge.yml`, `docs/release-review/`, `docs/reviews/`, `prompts/` and multiple `tests/07-*.mjs`; ownership of those is not claimed.

## Distinct follow-up ownership

- F1: **Scale normalization / prototype-hardening** — narrow static implementation-location audit and future pure validator property-test matrix; no browser.
- F2: **OS preference precedence / lifecycle** — inspect current helper JS source and derive explicit expected policy and g1/g2 subscription falsifiers; no browser.
- F3: **Persistence failure/rehydration** — inspect storage adapter actual JS implementation and design fault injection boundaries, including malformed restored bytes and denied writes; no browser.

Each follow-up must retain HOST-only, source read-only, a unique report path and exact OCP checkpoint, with the full recursive delegation and campaign rule. A dispatch receipt proves only delivery, not verification.

## Remaining questions

- What does the **actual JS implementation** of `createAccessibilityPreferences` do for each invalid type/value? Not inferred from `.d.ts`.
- Is there any DG adapter implementation consuming this preference helper, and if so what is its storage key/schema, validation rule and OS preference policy?
- Does persistence fail open to defaults or retain ephemeral values on denial? Does it distinguish denied write from success?
- What are numerical textScale boundaries and required contrast/AT acceptance thresholds? The examined sources do not specify them.

## Final evidence

Pre-final report SHA-256: `8a4358a3758a6077fa55804de367f47dc4d01f2ae245af34995dd5ddf563473c` (`sha256sum`, exit 0). `git diff --no-index -- /dev/null docs/reviews/scene-view-preference-validation-fu.md` exited 1 (normal for new file), showing `new file mode 100644` and `@@ -0,0 +1,84 @@`; path-specific `git status --short` exited 0 with `?? docs/reviews/scene-view-preference-validation-fu.md`. No production test or accessibility pass is asserted. Three distinct follow-ups are specified above but **not dispatched** in this run; no receipt exists.
