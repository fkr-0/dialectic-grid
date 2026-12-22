# Scene View v1 — accessibility text mirror and focus matrix

Status: **static acceptance design**, 2026-11-20. OCP `DIALECTIC-GRID-20261120-SCENE-VIEW-A11Y-MATRIX-E63A20-20261120-1A7F1B`. This is not proof of a DOM, Canvas adapter, automated browser run, accessibility conformance, or a production scene exporter.

## Evidence / exact read-only commands

| Command | Exit | Observed output or invariant |
|---|---:|---|
| `git rev-parse HEAD` | 0 | `25b4265de3afcd0847f22a4fe389b73e6662857a` |
| `git status --short` | 0 | `?? agent-prompts/`, `?? bridge.yml`, `?? docs/release-review/`, `?? docs/reviews/`, `?? prompts/` (unrelated pre-existing untracked paths, preserved) |
| `git show agent/dg-scene-view-oracle-20261120:docs/architecture/scene-view-v1-contract.md` | 0 | Header: `Scene View v1 — candidate read-only renderer seam`; "proposed contract and fixture oracle", explicitly **not** a production Rust export or wire format. |
| `nl -ba /home/user/code/arcade-runtime/src/ui.d.ts` | 0 | Exports `createAccessibilityPreferences` (5), `createFocusNavigator` (8), `createGridFocusNavigator` (9), `createArcadeNoticeQueue` (6), `resolveSafeAreaLayout` (28), Canvas text/draw functions (14–29); types from `./index.js` (32–47). No scene ingestion or DOM mirror declaration. |
| `rg -n 'WORLD_WIDTH\|WORLD_HEIGHT\|DISTRICT_WIDTH\|DISTRICTS' src/world.rs` | 0 | `DISTRICT_WIDTH=48`, `WORLD_HEIGHT=20`, `WORLD_WIDTH=DISTRICT_WIDTH*3` at 30–32; ordered districts at 118–122. |
| `rg -n 'world_view_x_start\|world_view_start\|push_world_cell' src/render.rs` | 0 | Call sites 75, 187, 189; definitions 210, 426, 437. |
| `rg -n 'enum Command\|Move\|Pulse\|Visit\|Encounters\|parse' src/command.rs src/game.rs` | 0 | Movement parser `src/command.rs:179–182`; `pulse` 214, `encounters` 220, `visit` 226; `Game::execute` `src/game.rs:369`. |

The candidate contract requires an immutable coherent snapshot, `world.width=144`, `height=20`, global coordinates, ordered districts [0,47], [48,95], [96,143], a viewport width ≤48, and client-clipped overlays. It stipulates an independent **semantic DOM or text-mode mirror** for Canvas, keyboard navigation, high contrast, reduced motion, and announcements. None are asserted implemented. Its `render_tick` is presentation sequencing, not gameplay time, governance authority, or an input/permit token.

## Grounded source behavior and non-equivalences

- **Global versus visible:** `src/world.rs:30–32,73–77,118–122,163–171` proves three districts ×48 = **144 global x cells**, 20 rows; the terminal renderer's `WORLD_LANE_WIDTH=3+48` is a **map display lane with a 3-character row prefix**, not a 51-cell world (`src/render.rs:5–9,178–190`). Actual cells = `min(columns,51)-3` and then `min(...,world.width())`; at 80 columns it shows exactly 48 cells. `world_view_x_start` centers/clamps around the player's global x rather than changing coordinates (`src/render.rs:437–446`). Thus x=48 is a district seam in global coordinates, **not** cell zero in a second world; x=143 is valid but may be outside the viewport.
- **Drawing order:** `src/render.rs:210–237` returns at first match: player > landmark > fixture > hazard > live roaming encounter > tile; this is *visual occlusion*, not semantic deletion. At a coordinate with multiple entities, mirror separate identities and labels rather than treating the top glyph as the only entity. The terminal's fallback `unwrap_or(MaterialId::Concrete)` at 235 is not permission to silently decode unknown scene material IDs; the candidate contract explicitly rejects unknown IDs.
- **Status:** `src/game.rs:148–164,190–199` stores game, player and status; `src/render.rs:130–167` renders mode, global position, world and governance revisions separately. Footer `src/render.rs:387–424` truncates status and derives a color/word role by substring; semantic mirror must retain the **full message** and explicit severity, never infer severity from color or truncated footer. `src/render.rs:239–365` lists sidebar labels and truncates them to width. `src/game.rs:369–389,441–447` has real command/status handling, but **does not specify keyboard focus or DOM key binding**.
- **Encounter life:** `src/game.rs:2909–2916` returns no roaming encounter once claimed for its district; otherwise computes one from district and cycle. `src/game.rs:2918–2939` can still summarize a cycle and logged/live state. Claimed/rotated objects require focus recovery; never retain a focus target merely because a former glyph was drawn.
- **Arcade declaration:** `/home/user/code/arcade-runtime/src/ui.d.ts:1–47` names UI helpers but specifies neither their runtime behavior nor DOM/live region contract. Treat adapter mappings below as requirements to test, **not** claims of API implementation.

## Proposed semantic tree / stable identifiers

`scene` (named region, title "Dialectic Grid") → `summary` (district, global position, mode, world/rules revision) → `commands` (Help, Explore/Build mode, Map navigation, Visit/Interact, Encounters, Status) → `map` (named region with viewport bounds; optionally keyboard grid with one roving tab stop) → `objects` (stable ordered textual list of visible entities) → `status` (persistent full text) → `announcements` (dedicated live region). Keep a permanent skip-to-status / back-to-map route. Do not make all 960 visible tiles individual Tab stops. A compact text-mode alternative must make map content and commands operable without canvas.

Use semantic keys `player:<id>`, `district:<district-id>`, `hazard:<stable-id>`, `fixture:<stable-id>`, `landmark:<stable-id>`, `encounter:<per-cycle-id>`, and `tile:x:y` (global x/y). Keys are proposals, not current Rust exports. Deterministic map listing order: global `(y,x)` then type priority `player,landmark,fixture,hazard,encounter,tile` for co-located occupants; commands always precede dynamic map objects in Tab order. Show global coordinates and explicit `in viewport / outside viewport` classification; screen clipping never mutates coordinate identity. Avoid making virtual hidden objects keyboard-reachable unless the separate full-world text browser is deliberately selected.

## Static acceptance matrix (inputs → expected outcomes)

These are **test designs** for a future adapter. All assertions require semantic output and focus/announcement spies, not pixel snapshots alone. Prefix `SV-` IDs are stable review references.

| ID / concern | Input / setup | Expected accessible outcome |
|---|---|---|
| SV-01 focus order | 144×20 scene, viewport (0,0,48,20), player (4,4), two visible hazards, keyboard-only | Tab visits skip link, summary/command controls, one map entry, text objects/status link in declared deterministic order; no 960 per-cell Tab stops; Shift+Tab reverses without trapping. |
| SV-02 focus restoration | Focus encounter `encounter:c12:cypher-yard`, open/close encounter details without scene mutation | Return focus to the same stable encounter key. If details close via Escape, restore to trigger; no focus loss to body/canvas. |
| SV-03 disappearing encounter | Focus `encounter:c12:cypher-yard`; claim via `visit`, or advance to cycle 13 | Old encounter is removed from active list (source `game.rs:2909–2916`); focus moves to map summary/nearest surviving sibling, with one polite "encounter no longer active" message; not to removed node; new per-cycle key is distinct. |
| SV-04 keys and authority | With map active press Arrow/WASD, Enter, Space, Escape, Tab, and type in command input | Arrow/WASD navigation is explicitly defined (roving cursor vs game movement) and announced; only submitted authorized game commands may mutate state; Enter/Space activate focused controls; Escape dismisses overlays; Tab preserves normal focus navigation. Do not hijack WASD while typing or grant Canvas authority. Rust text parser maps WASD to movement (`command.rs:179–182`), not browser key events. |
| SV-05 status mirror | World rev 7, rules rev 3, player (48,11), mode Builder, long `status` > terminal width | Text mirror states `Archive Annex; position 48,11; Builder; world revision 7; rules revision 3`, and full untruncated status, with labels independent of ANSI colors; canvas is ignorable to AT if fully mirrored. |
| SV-06 overlap semantics | Player, landmark, hazard at same (47,11); tile material 8 | Canvas chooses player glyph by renderer ordering; text inventory retains separate player, landmark, hazard and underlying tile material labels in deterministic order; hazard not silently hidden from screen reader. |
| SV-07 live-region throttle | Receive 30 unchanged presentation ticks in 1 s, then movement and a warning | Zero repeated announcements for identical semantic state; one coalesced position update at bounded rate (proposed ≤1 per 500 ms), warning announced once promptly and not overwritten by cosmetic tick. `render_tick` alone never triggers speech. |
| SV-08 announcement priority | Queue repeated low-priority viewport pans, one error, then a successful command | Duplicate pans collapse; warning/error interrupts or precedes low-priority message, remains readable in persistent status; success is announced once after warning without contradictory simultaneous live regions. Throttle values are proposed acceptance thresholds, not Arcade defaults. |
| SV-09 high contrast | Set accessibility preference high contrast; material colors and active hazard use same hue | Distinguish state by text, icon/shapes and visible focus indicator; no status or hazard conveyed only by hue; UI passes contrast audit (normal text ≥4.5:1, large ≥3:1) when rendered. No claim of current color ratios without browser/pixel proof. |
| SV-10 reduced motion | Reduced-motion preference true; animated cursor, flashing hazard, scrolling notices | Animations/flash/parallax off or reduced to nonessential static changes; no loss of encounter, warning or cursor state; source snapshot/tick and game cycle unchanged by preference. |
| SV-11 missing texture | Material 8 sprite fails or context lost; scene material ID remains valid | Render named noninteractive placeholder or glyph fallback and accessible `cipher-glass (texture unavailable)`; retain prior scene and world revision. Invalid material ID 99 is **rejected scene**, not rendered as concrete; persistent error and snapshot re-request. |
| SV-12 overlays | Player and 2 hazards share viewport, modal details opened over scene; notice queue active | Modal traps focus only while open, closes to opener or map summary if opener vanished; background controls inert during modal; no duplicate entity focus targets from visual overlay; notices remain semantic and are not obscured by canvas-only UI. |
| SV-13 viewport clipping | Viewport (40,0,48,20) crosses x=47/48; hazards at x=39,47,48,88 | Draw/list in-viewport 47/48 only (x=40…87), retain global x values; offscreen x=39/88 do not receive hitboxes/focus in viewport; full-world text summary may still report offscreen counts separately. |
| SV-14 far seam | Viewport (96,0,48,20), player x=143, district Signal Vault | Last valid global x=143 maps to local column 47; x=144 rejected, not wrapped to 0; district attribution remains Signal Vault. |
| SV-15 small safe area | UI width insufficient for panel+map and reduced viewport height | Text summary, command navigation and full status remain operable, map/list resize or scroll; no focusable element is visually clipped without an alternate navigation route; check safe-area layout (helper name in `ui.d.ts:28` is not a guarantee). |
| SV-16 stale scene | Delta skipped/out of order, revision rollback, duplicate IDs, or invalid viewport | Fail transaction atomically, preserve last coherent text/map/focus, announce "scene unavailable; refreshing" once, request full snapshot; do not partially install overlays or silently grant edits. |

## Test harness outline (future, not executed)

1. Seed deterministic snapshots and one transition per SV case; independently assert source view IDs, global coordinates and semantic serialization.
2. Mount an adapter in a DOM-capable non-browser test harness; inspect roles/names/Tab order/activeElement and full text, spy on live-region messages with fake time. Test `Escape` and removed target restoration.
3. Run optional real screen-reader/keyboard and contrast/animation checks in a separately authorized browser lane. This review intentionally runs **no browser, GPU, npm, CDN or network**.
4. Never deduce screen-reader conformance from `ui.d.ts` helper availability or terminal `render.rs` output.

## Risks / open seams

- **R1 critical:** Neither source nor type declarations provide a production scene export, DOM mirror, focus restoration or live-region implementation. Every SV case is presently an acceptance target, not a pass.
- **R2 high:** Terminal glyph priority obscures overlapping entities; semantic mirror must preserve hidden hazard/fixture labels and avoid misleading absent-object speech.
- **R3 high:** Text-mode status must not copy width-truncated terminal footer, infer severity solely from color/substring, or interpret `render_tick` as gameplay time.
- **R4 high:** Keyboard navigation may conflict with game WASD, editing input, modality and observer permissions; adapter must send only validated commands through game/session authority.
- **R5 medium:** Claim/rotation removes encounter identity and can strand focus; use keyed fallback plus single update.
- **R6 medium:** Viewport bounds and global district seams can be confused with local tile coordinates; assert 48 visible versus 144 global, including x=47/48 and x=95/96.
- **R7 medium:** Reduced-motion and high-contrast semantics are undeclared in this `ui.d.ts`; dependency behavior must be examined independently before integration.

Scope: HOST ONLY; original repository source untouched; this review document is the sole owned repository file. Existing atomic/fixture review intentionally not duplicated.
## Three uniquely identified operator follow-up prompts (prepared, **not dispatched**)

The scope permits writing only this review path. The native operator's `chatgpt-ops ps` was read-only and succeeded (`open: 615 ready · 32 working · 130 retry`); no physical capacity or permission rejection was observed because no dispatch mutation was attempted. Materializing three separate prompt files or dispatching from unrelated repository-owned files would exceed exclusive write ownership. These executable prompt bodies are preserved here for authorized extraction/admission; this is a **scope conflict**, not a claimed fleet failure.

### DG-SV-A11Y-FOCUS-FALSIFY-20261120-E63A20-A

Target OCP task: `DG-SV-A11Y-FOCUS-FALSIFY-20261120-E63A20-A` (new exact identity, check canonical store before create). Title: Focus restoration and disappearing encounter falsification. Deliverable: `docs/reviews/scene-view-focus-falsification.md` in independently claimed ownership; report exact test commands/outputs, Git state and final `agent_checkpoint`. Parent: `DIALECTIC-GRID-20261120-SCENE-VIEW-A11Y-MATRIX-E63A20-20261120-1A7F1B`.

Prompt:

> @projmgrauth — Set repo: dialectic-grid. HOST ONLY, original source read-only; no browser, GPU, npm, CDN, network Git, deployment, or source edits. Read candidate with `git show agent/dg-scene-view-oracle-20261120:docs/architecture/scene-view-v1-contract.md`, inspect `src/render.rs`, `src/game.rs`, and `/home/user/code/arcade-runtime/src/ui.d.ts`, and read `docs/reviews/scene-view-a11y-matrix.md`. Independently challenge SV-01–04 and SV-12: inspect exact game.rs encounter claim/rotation and command.rs input path; enumerate deterministic focus keys, modal Escape restoration, removed-node fallback and observer restrictions. Provide static adversarial cases and file:line citations. No DOM implementation or browser claims. Own exclusively `docs/reviews/scene-view-focus-falsification.md`. Do not duplicate atomic/fixture review. No DOM-implementation claims. Verify artifact and report exact command evidence. Treat the parent review as hypothesis to falsify, not authority.

```text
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
```

### DG-SV-A11Y-SEMANTIC-LIVE-20261120-E63A20-B

Target OCP task: `DG-SV-A11Y-SEMANTIC-LIVE-20261120-E63A20-B` (new exact identity, check canonical store before create). Title: Semantic/status and live announcements seam. Deliverable: `docs/reviews/scene-view-semantic-live-seam.md` in independently claimed ownership; report exact test commands/outputs, Git state and final `agent_checkpoint`. Parent: `DIALECTIC-GRID-20261120-SCENE-VIEW-A11Y-MATRIX-E63A20-20261120-1A7F1B`.

Prompt:

> @projmgrauth — Set repo: dialectic-grid. HOST ONLY, original source read-only; no browser, GPU, npm, CDN, network Git, deployment, or source edits. Read candidate with `git show agent/dg-scene-view-oracle-20261120:docs/architecture/scene-view-v1-contract.md`, inspect `src/render.rs`, `src/game.rs`, and `/home/user/code/arcade-runtime/src/ui.d.ts`, and read `docs/reviews/scene-view-a11y-matrix.md`. Independently verify SV-05–08 and SV-11: analyze full game.status versus render truncation, overlay z-order, notice/helper declarations in exact arcade-runtime ui.d.ts, timestamp/coalescing semantics. Write verifiable static input→expected message sequences and risks; do not infer actual DOM or run browser. Own exclusively `docs/reviews/scene-view-semantic-live-seam.md`. Do not duplicate atomic/fixture review. No DOM-implementation claims. Verify artifact and report exact command evidence. Treat the parent review as hypothesis to falsify, not authority.

```text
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
```

### DG-SV-A11Y-VIEWPORT-PREFS-20261120-E63A20-C

Target OCP task: `DG-SV-A11Y-VIEWPORT-PREFS-20261120-E63A20-C` (new exact identity, check canonical store before create). Title: Viewport, preference and fallback boundary. Deliverable: `docs/reviews/scene-view-viewport-preferences.md` in independently claimed ownership; report exact test commands/outputs, Git state and final `agent_checkpoint`. Parent: `DIALECTIC-GRID-20261120-SCENE-VIEW-A11Y-MATRIX-E63A20-20261120-1A7F1B`.

Prompt:

> @projmgrauth — Set repo: dialectic-grid. HOST ONLY, original source read-only; no browser, GPU, npm, CDN, network Git, deployment, or source edits. Read candidate with `git show agent/dg-scene-view-oracle-20261120:docs/architecture/scene-view-v1-contract.md`, inspect `src/render.rs`, `src/game.rs`, and `/home/user/code/arcade-runtime/src/ui.d.ts`, and read `docs/reviews/scene-view-a11y-matrix.md`. Independently challenge SV-09–10 and SV-13–16: demonstrate 48 visible versus 144 global, seam mapping x=47/48 and x=95/96, clipping and focus exclusions, high-contrast/reduced-motion preferences, missing texture versus invalid material. Produce minimal static oracle cases and source line evidence; no GPU/browser/npm. Own exclusively `docs/reviews/scene-view-viewport-preferences.md`. Do not duplicate atomic/fixture review. No DOM-implementation claims. Verify artifact and report exact command evidence. Treat the parent review as hypothesis to falsify, not authority.

```text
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
```

