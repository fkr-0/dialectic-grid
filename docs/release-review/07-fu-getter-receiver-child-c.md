@projmgrauth
Set repo: dialectic-grid

## Canonical operator-control-plane follow-up
Unique OCP identity: DIALECTIC-GRID-DG07-JSON-FALLBACK-ACCESSOR-ORACLE-FU-20261121-C-2E0C67
Catalog prompt id: dialectic-grid-dg07-json-fallback-accessor-oracle-fu-20261121-c-2e0c67
Parent: DIALECTIC-GRID-DG07-GETTER-RECEIVER-IDENTITY-FU-20261120-65C8EE-20261120-EBB120
Priority: 75

# Successful text/json fallback selection oracle

HOST ONLY. Baseline 25b4265; candidate 7f07e44. This lane is exclusively the successful-response fallback selection matrix; do not re-run the parent's prototype/Proxy/identity-changing receiver matrix and do not inspect the HTTP !ok text path (separately owned). Read docs/release-review/07-fu-getter-receiver.md and inspect current canonical sibling tasks before work.

Ownership: read-only implementation comparison; add a uniquely named isolated fake-fetch test file plus docs/release-review/07-fu-json-fallback-accessor.md. No source edits.

Test selection and invocation behavior for:
- response.text absent;
- response.text explicitly undefined;
- response.text non-callable data value;
- response.text getter returns non-callable;
- response.json exists, absent, non-callable or throws;
- text getter throws and ensure whether json fallback is reached;
- text method rejects and ensure no unintended json retry;
- text method succeeds and json is never touched.
Track every property getter, function invocation and fetch call. Define intended compatibility contract from observed baseline/candidate source, distinguishing fallback selection from provider error catch/report behavior (do not own that outer integration seam).

Acceptance:
1. At least 8 fake-fetch cases with exact counters and deterministic results.
2. Verify method this binding only as a consistency check; no broad Proxy/prototype identity tests.
3. Read baseline and candidate source independently; cite lines and exact SHA256.
4. Run isolated tests on both commits with exact commands/results; explain differences and limits.
5. Preserve only the isolated test file and the named report. No implementation changes, commit, push, tag, merge, CI or deployment.
6. Record exact canonical task-ID checkpoint and useful structured followups.

No browser, device, real provider, network, CI, deployment, cleanup, legacy next.md or duplicate dispatch. Host/fake-fetch only. Preserve unrelated checkout changes.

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
evidence

SPECIAL CAMPAIGN RULE: Dispatch AT LEAST THREE actual distinct follow-up ChatGPT ABC
operator OCP prompts based on your own investigation, with precise narrower ownership,
tests and verifiable deliverables; copy this entire section unchanged into all three.
Prefer independent verification, edge-case tests, integration seam checks over competing
source edits. Where dispatch is fail-closed due to permissions or fleet capacity,
preserve 3 fully executable, uniquely identified prompt files and report the exact
blocker rather than bypassing the operator. Do not recursively generate duplicate or
low-value tasks just to reach a count.
