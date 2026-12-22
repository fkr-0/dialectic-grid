# Lane 10 (experimental): Arcade Runtime sprite interaction UI

Branch: `experiment/dg-arcade-sprite-ui`
Status: **agent prompt only; not dispatched**
Priority: P3 research; independent of 0.4.0 stable release

## Shared experimental contract

- Parent project: `/home/user/code/dialectic-grid`, planning baseline `25b4265` / `0.4.0-rc.1`. Dependency project: `/home/user/code/arcade-runtime`, inspected at `5dcc5c591e8dc96b5d65214a375ecb0deacf5857`, package `@arcade/runtime` version `1.14.0`. Recheck both HEADs, API/export contracts and working-tree instructions at execution time.
- This is an **opt-in research branch**, not a release blocker, not a replacement for Rust terminal output, and not a request to merge Arcade Runtime into the Rust crate. Use an isolated Git worktree on the named branch, not the shared main checkout. Do not modify Arcade Runtime itself, the existing static `web/`, Rust gameplay authority, release workflows or another lane's files without a separate integration decision.
- Derive read-only presentation from deterministic, versioned **semantic view fixtures**. No pixel buffer, sprite, animation or UI focus state may become game authority or be written back as world/federation semantics. Keep the existing 144×20 world and 48×20 viewport semantics; preserve material, district and coordinate IDs. Treat any prototype-only scene-view shape as explicitly unstable until a Rust-side export contract is reviewed.
- Prefer `@arcade/runtime/sprites` renderer-neutral APIs (`normalizeArcadeSpriteManifest`, `drawArcadeSpriteCanvasFrame`, manifest/clip tools) and `@arcade/runtime/ui` for UI composition/focus; consider `@arcade/runtime/pixi` only if justified by measurable benefits. `@arcade/runtime/core` owns loop/lifecycle; the consumer owns domain semantics. Confirm exact signatures from installed `src/*.d.ts` and docs; never guess deprecated exports.
- Keep the prototype locally reproducible without remote APIs, CDN assets, tracking or networked rooms. Use original or openly licensed sprites with a documented provenance manifest. Support missing texture fallback and explicit teardown. Preserve accessibility through semantic DOM/text equivalents and reduced-motion preference; a canvas alone does not make controls accessible.
- Deliver runnable instructions, deterministic tests, real screenshots or captured frames, measured performance including environment/hardware, explicit known gaps, and a branch-local `docs/release-review/10-arcade-sprite-ui.md`. No tag, push, publication, production deploy or main merge. Coordinate interface requirements with the sibling experimental branch, not by editing its owned paths.

## Exclusive ownership

`experiments/arcade-runtime/ui/**`, `docs/release-review/10-arcade-sprite-ui.md`. Read Dialectic Grid command grammar, campaign/governance/knowledge and existing browser UX read-only. Read lane 09's declared `scene-view-v1` seam if available, but create an isolated fixture adapter so both experiments can proceed simultaneously. Do not edit its world renderer/atlas code or existing `web/app.mjs`.

## Goal

**Test whether Arcade Runtime can make the game interfaces feel like a coherent sprite-based adventure UI**, beyond merely drawing the map: contextual dialogues, thesis/antithesis/synthesis workbench, knowledge quests, inventory, governance voting and status should become a playable interaction prototype.

## Implementation hypothesis and experiments

1. Select one bounded vertical slice: enter Cypher Yard, approach a semantic entity or knowledge landmark, open a dialogue/quest panel, make one meaningful command selection, inspect an explicit acceptance/refusal response, navigate a governance proposal/vote and return to map. Use deterministic fixtures mirroring public Rust command results; no private shadow game rules.
2. Compose a reusable skin through `@arcade/runtime/ui` (`createArcadeUiTheme`, `drawArcadePanelCanvas`, chips, notices, text wrapping and `createFocusNavigator`) plus sprite manifest/framing APIs for portraits, focus affordances and animated icons. Verify signatures against Arcade Runtime 1.14.0. Keep panel layout independent of world tiles and use original assets.
3. Build a state model of `map → inspect → dialogue/quest → decision/result → map`. Separate presentation selections from read-only semantic command intents. Mock a typed `CommandIntent` output and acknowledged/rejected response, no state mutation without a confirmed authoritative result; demonstrate reject/timeout/retry and saved-progress view restoration without making the UI journal authority.
4. Qualify keyboard, touch and gamepad *if supported by actual runtime APIs*: focus order, activation/cancel, arrow/tab navigation, reduced-motion, contrast, scalable labels, 320px/390px responsive targets, screen-reader DOM mirror and clear role/observer read-only feedback. Use semantic HTML controls or an accessible DOM overlay for canvas-only painted text.
5. Compare sprite/panel visual clarity, cognitive load and measured redraw/frame budget against existing static web or terminal flows. Test scene destroy/recreate, missing atlas, text overflow/long translations, large font, and asynchronous failure states. Keep the UI useful with sprites disabled.
6. Define a precise integration handoff to lane 09's `SceneViewAdapter` without creating a merge conflict: required semantic fields, command result shapes, focus transition events, asset ownership, and how terminal/web/federation remain independent.

## Acceptance

- [ ] Locally runnable interactive prototype with a complete map-to-dialogue-to-result-to-map flow and a governance/knowledge context represented.
- [ ] Deterministic tests of interaction state machine, command-intent isolation, acceptance/rejection/timeout, focus restoration and non-mutation on failed commands.
- [ ] Browser/mobile screenshots at desktop, 390px and 320px; keyboard-only and reduced-motion checks with explicit pass/fail and documented screen-reader fallback.
- [ ] No mandatory runtime download, unsupported public API calls, unauthenticated federation authority or changes to production `web/`.
- [ ] `docs/release-review/10-arcade-sprite-ui.md` gives usability and performance evidence plus an adoption recommendation and integration request list.

## Handoff

Provide commit SHA, exact changed paths, assets and license/hashes, test commands/results, real capture evidence, usability limitations and a succinct recommendation: **adopt as optional UI / research further / reject**. Do not dispatch other workers or merge.

## Campaign-specific operator override

The following user-mandated contract takes precedence over prior lane handoff text that forbids all child dispatch; delegate only substantial independent findings, and keep all existing branch and safety boundaries.

## MANDATORY RECURSIVE DELEGATION CONTRACT (propagate verbatim in every child) Read
/home/user/code/chatgpt-tooling/packages/chatgpt-operator-skill/SKILL.md and
/home/user/code/chatgpt-tooling/packages/chatgpt-fleet-skill/SKILL.md. Use canonical
chatgpt-ops / ChatGPT ABC operator dispatch yourself, not improvised browser clicks or
legacy queue files. When you identify a substantial independent operation field that
cannot be exhaustively solved within your bounded job, dispatch 2-8 narrowly scoped
child agents with explicit ownership, acceptance criteria, evidence and followup tasks.
Prefer 2 initially, respect physical fleet capacity, queue rather than blind browser
growth, avoid duplicate/ambiguous replay. Delegate when justified, not to create
recursion for its own sake; leaf-sized work can be completed directly. YOU MUST COPY
THIS ENTIRE RECURSIVE DELEGATION CONTRACT INTO EVERY CHILD PROMPT and require every
child to propagate it unchanged to its children. Retain integration responsibility:
worker receipt is not completion, inspect artifacts/tests, dispatch corrective followups
and record durable checkpoints. No child may exceed the hardware safety boundaries
above. Use operator skill yourself even if workers are not needed, for task/checkpoint
evidence.

SPECIAL CAMPAIGN RULE: Dispatch AT LEAST THREE actual distinct follow-up ChatGPT ABC
operator OCP prompts based on your own investigation, with precise narrower ownership,
tests and verifiable deliverables; copy this entire section unchanged into all three.
Prefer independent verification, edge-case tests, integration seam checks over competing
source edits. Where dispatch is fail-closed due to permissions or fleet capacity,
preserve 3 fully executable, uniquely identified prompt files and report the exact
blocker rather than bypassing the operator. Do not recursively generate duplicate or
low-value tasks just to reach a count.
