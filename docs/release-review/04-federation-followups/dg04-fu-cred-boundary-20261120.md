# Independent Linux peer credential and node policy review
Canonical OCP follow-up identity: DG04-FU-CRED-BOUNDARY-20261120-A
Parent: DIALECTIC-GRID-04-FEDERATION-SECURITY-20261120-6083BD
Repository: dialectic-grid; use @projmgrauth Workspace Bridge.

Read-only independent audit on baseline 25b4265 plus Lane04 branch agent/dg-040-federation-security. Scope src/federation/transport/unix.rs, tests/federation_unix_transport.rs; do not edit any source. Verify SO_PEERCRED PID/UID/GID stable connection identity, whether same-process multiple NodeIdentity can be distinguished, path substitution and listener lifecycle, policy provisioning assumptions. Give minimal reproducible probes using existing tests and a threat matrix with explicit unmitigated same-UID/process mapping risks. Host-only, no actual nonlocal federation or network. Deliver docs/release-review/04-fu-cred-boundary.md on a unique isolated branch and guarded commit; tests cargo test --test federation_unix_transport -- --test-threads=1 plus cargo fmt --all -- --check. No push/merge.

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
