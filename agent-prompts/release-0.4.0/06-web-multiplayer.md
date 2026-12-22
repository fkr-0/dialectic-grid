# Lane 06: Multiplayer convergence and transport failure

Branch: `agent/dg-040-web-multiplayer`
Priority: P1 (0.4.0 release qualification)
Status: **prompt only; not dispatched**

## Shared contract

- Repository: `/home/user/code/dialectic-grid`. Planning baseline: `25b4265` on local `main` (four commits ahead of `origin/main` at review). Version is `0.4.0-rc.1`; target is a defensible **0.4.0 stable** candidate, not a 1.0 rewrite.
- Work on the **unique branch** named below, preferably in an isolated worktree through the configured Workspace Bridge project tooling. Inspect latest HEAD, status, AGENTS/instructions, active workers and claims before starting; record any drift from the planning baseline. Do not modify the shared `main` checkout. Preserve the existing untracked `bridge.yml` and unrelated work.
- Implementation is authorized only within the stated ownership. Other lanes may be read but not edited. If a seam requires a change outside ownership, document a concrete integration patch/request for the release integrator; coordinate before modifying shared files.
- No tags, push, publish, Pages deployment, live network/realm activity, external service credentials, or destructive cleanup. Avoid adding large production dependencies. Prefer backward-compatible changes and bounded, deterministic behavior.
- Deliver a concise branch-local `docs/release-review/06-web-multiplayer.md` with pre/post Git state, exact tests/exits, changed paths, residual risks, contract decisions, and integration requirements. Any failing pre-existing test must be distinguished from new failures. Run `cargo fmt --all -- --check`, `cargo check --all-targets`, `cargo clippy --all-targets --all-features -- -D warnings`, `cargo test --all-targets -- --test-threads=1`, and `node --test tests/web_*.mjs` when applicable, at least narrow tests plus a justified broader gate. Provide a guarded commit on your branch only; do not merge.
- Acceptance is evidence, not assertion: include exact reproducible commands, raw or summarized exit results, a targeted regression for each defect fixed, and explicit limitations. Avoid speculative rewrites.

## Ownership

`web/multiplayer.mjs`, new `tests/web_multiplayer_release.mjs`, optional narrowly scoped multiplayer doc. Read but do not edit `web/app.mjs`, `web/core.mjs`, or shared `tests/web_core.mjs`.

## Objective

Make optional collaboration safe under message disorder, disconnection and hostile inputs.

## Work

1. Test three-peer concurrency, same-field conflicts, turn ownership/role enforcement, Lamport ties, duplicate IDs, reordered frames, size caps and divergence detection with deterministic fake transports.
2. Falsify host loss, silent disconnect, failed send rollback, stale member reenrollment, reconnect/rehost and no post-close mutation; identify unsupported auto-recovery explicitly.
3. Review WebSocket relay actor-spoofing risk and PeerJS signaling availability dependency. Ensure docs/UX do not present unauthenticated actor IDs or SHA-256 as peer authentication.
4. Surface required controller/UI integration changes as a structured request to lane 08; avoid reaching into app.mjs. Do not deploy a relay or contact public signaling during tests.

## Acceptance criteria

- [ ] All participants converge or fail closed with visible non-authoritative status; no spectator mutation or unauthorized turn.
- [ ] Transport tests use simulated failures, bounded messages and no external network; retry semantics are proven not guessed.
- [ ] `docs/release-review/06-web-multiplayer.md` includes reproducible event schedules and trust caveats.

## Handoff

1. List every changed path and test result, commit SHA and intended merge order.
2. Describe conflicts/seams to other lanes without modifying their owned files.
3. If a release-critical defect cannot be safely fixed within ownership, mark **blocked** with a minimal reproduction and a narrowly scoped corrective prompt; do not claim success.
4. Do not dispatch further agents or merge into main as part of this prompt.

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
