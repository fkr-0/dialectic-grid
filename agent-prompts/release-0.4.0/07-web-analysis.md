# Lane 07: Argument analysis correctness and provider safety

Branch: `agent/dg-040-web-analysis`
Priority: P1 (0.4.0 release qualification)
Status: **prompt only; not dispatched**

## Shared contract

- Repository: `/home/user/code/dialectic-grid`. Planning baseline: `25b4265` on local `main` (four commits ahead of `origin/main` at review). Version is `0.4.0-rc.1`; target is a defensible **0.4.0 stable** candidate, not a 1.0 rewrite.
- Work on the **unique branch** named below, preferably in an isolated worktree through the configured Workspace Bridge project tooling. Inspect latest HEAD, status, AGENTS/instructions, active workers and claims before starting; record any drift from the planning baseline. Do not modify the shared `main` checkout. Preserve the existing untracked `bridge.yml` and unrelated work.
- Implementation is authorized only within the stated ownership. Other lanes may be read but not edited. If a seam requires a change outside ownership, document a concrete integration patch/request for the release integrator; coordinate before modifying shared files.
- No tags, push, publish, Pages deployment, live network/realm activity, external service credentials, or destructive cleanup. Avoid adding large production dependencies. Prefer backward-compatible changes and bounded, deterministic behavior.
- Deliver a concise branch-local `docs/release-review/07-web-analysis.md` with pre/post Git state, exact tests/exits, changed paths, residual risks, contract decisions, and integration requirements. Any failing pre-existing test must be distinguished from new failures. Run `cargo fmt --all -- --check`, `cargo check --all-targets`, `cargo clippy --all-targets --all-features -- -D warnings`, `cargo test --all-targets -- --test-threads=1`, and `node --test tests/web_*.mjs` when applicable, at least narrow tests plus a justified broader gate. Provide a guarded commit on your branch only; do not merge.
- Acceptance is evidence, not assertion: include exact reproducible commands, raw or summarized exit results, a targeted regression for each defect fixed, and explicit limitations. Avoid speculative rewrites.

## Ownership

`web/analysis.mjs`, new `tests/web_analysis_release.mjs`, analysis-specific documentation. Read but do not modify `web/app.mjs`, `web/core.mjs` and shared tests.

## Objective

Ship honest, explainable local argument feedback with a safe opt-in external provider path.

## Work

1. Create an adversarial fixture corpus for unsupported claim flags, fallacy heuristics, evidence strength and counterargument suggestions; quantify false positives and remove language claiming ground truth.
2. Falsify JSON provider responses, timeouts, empty/malformed/surplus fields, oversized output, weird Unicode, invalid endpoint shapes and transient failures; local analysis must remain usable.
3. Inspect endpoint/key handling for browser privacy, credential exposure and accidental transmission; require explicit opt-in and honest on-device versus remote messaging through lane 08 integration note.
4. Keep provider tests local with a fake fetch; avoid real API calls. Ensure analysis stays advisory and cannot mutate authoritative grid/provenance.

## Acceptance criteria

- [ ] Provider failures preserve local report and display bounded errors; no silent authority substitution or accidental upload.
- [ ] Deterministic test corpus documents known heuristic limits and rejects forged/malformed provider structure.
- [ ] `docs/release-review/07-web-analysis.md` provides privacy boundary and explanation-quality examples.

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
