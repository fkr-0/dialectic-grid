# Lane 04: Federation trust and snapshot safety

Branch: `agent/dg-040-federation-security`
Priority: P1 (0.4.0 release qualification)
Status: **prompt only; not dispatched**

## Shared contract

- Repository: `/home/user/code/dialectic-grid`. Planning baseline: `25b4265` on local `main` (four commits ahead of `origin/main` at review). Version is `0.4.0-rc.1`; target is a defensible **0.4.0 stable** candidate, not a 1.0 rewrite.
- Work on the **unique branch** named below, preferably in an isolated worktree through the configured Workspace Bridge project tooling. Inspect latest HEAD, status, AGENTS/instructions, active workers and claims before starting; record any drift from the planning baseline. Do not modify the shared `main` checkout. Preserve the existing untracked `bridge.yml` and unrelated work.
- Implementation is authorized only within the stated ownership. Other lanes may be read but not edited. If a seam requires a change outside ownership, document a concrete integration patch/request for the release integrator; coordinate before modifying shared files.
- No tags, push, publish, Pages deployment, live network/realm activity, external service credentials, or destructive cleanup. Avoid adding large production dependencies. Prefer backward-compatible changes and bounded, deterministic behavior.
- Deliver a concise branch-local `docs/release-review/04-federation-security.md` with pre/post Git state, exact tests/exits, changed paths, residual risks, contract decisions, and integration requirements. Any failing pre-existing test must be distinguished from new failures. Run `cargo fmt --all -- --check`, `cargo check --all-targets`, `cargo clippy --all-targets --all-features -- -D warnings`, `cargo test --all-targets -- --test-threads=1`, and `node --test tests/web_*.mjs` when applicable, at least narrow tests plus a justified broader gate. Provide a guarded commit on your branch only; do not merge.
- Acceptance is evidence, not assertion: include exact reproducible commands, raw or summarized exit results, a targeted regression for each defect fixed, and explicit limitations. Avoid speculative rewrites.

## Ownership

`src/federation.rs`, `src/federation/**`, `tests/federation*.rs`. Read governance/world semantics but do not edit `src/governance.rs`, `src/world.rs` or other lanes.

## Objective

Release-qualify existing DGF1/DGS1/DGC1/DGT1 boundaries and Linux authenticated Unix transport, without promising unimplemented Internet federation.

## Work

1. Threat-model envelope length/version/checksum, authenticated node-origin binding, per-kind capabilities, revocation mid-flight, stalled/divergent replicas and snapshot-lineage recovery.
2. Add bounded malformed/truncated/oversized/reordered/duplicate/disconnect/reconnect cases, including partial stream frame and receiver atomicity, with explicit memory/time limits.
3. Check DGF1 v1/v2 and snapshot schema 2/3/4 compatibility and policy history; validate that rendered-frame bytes stay zero and no FNV integrity field is misdescribed as authentication.
4. Keep TCP/Tor/nonlocal identity and presence publication out of scope unless already safely supported. Document as separate post-0.4 roadmap with a precise auth seam.

## Acceptance criteria

- [ ] No unauthorized or malformed message mutates semantic state; capability revocation is effective on open channels and pending frames.
- [ ] Linux SO_PEERCRED tests and bounded loss/reconnect fixtures pass; no change to established wire tags without an approved migration.
- [ ] `docs/release-review/04-federation-security.md` includes threat matrix and honest local-only trust boundary.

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
