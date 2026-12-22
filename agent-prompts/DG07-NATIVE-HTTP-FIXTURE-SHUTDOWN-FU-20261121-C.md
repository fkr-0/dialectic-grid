# DG07-NATIVE-HTTP-FIXTURE-SHUTDOWN-FU-20261121-C

@projmgrauth
Set repo: dialectic-grid

## Canonical operator-control-plane follow-up
Unique OCP task identity: DG07-NATIVE-HTTP-FIXTURE-SHUTDOWN-FU-20261121-C
Suggested catalog prompt ID: dialectic-grid-dg07-native-http-fixture-shutdown-fu-20261121-c
Parent: DIALECTIC-GRID-NATIVE-STREAM-20261120-A58BBE
Priority: 75

## Exclusive ownership
Independently stress lifecycle cleanup of local HTTP/Undici fixtures after cancellation and normal settlement. This lane owns server/socket/keep-alive/process-handle teardown only; do not duplicate the parent timeout ordering assertions or other tasks' native reader semantics.

Create only:
- tests/07-fu-native-http-fixture-shutdown.mjs
- docs/release-review/07-fu-native-http-fixture-shutdown.md

## Investigation and acceptance
- Construct a bounded localhost fixture with stalled-header, stalled-body, normally settled, and keep-alive cases.
- Repeat startup/request/abort/close cycles (at least 20) and verify every tracked socket closes, no response remains writable, and no fixture timer survives teardown.
- Exercise server.close plus closeAllConnections and explicit socket destruction in carefully bounded cleanup paths; report which operations are actually necessary.
- Check for active handles only with a documented deterministic method; do not rely on arbitrary sleeps as sole evidence.
- Record iteration count, per-cycle request/response state, total duration, Node version, SHA-256 for test/report, and reproducible failures.
- node --test tests/07-fu-native-http-fixture-shutdown.mjs must exit 0 or provide an explicit failing reproducer.
- No production source edits, no shared-file edits, no commit/push/tag, no network beyond loopback, no browser/device/CI/deploy, no legacy next.md.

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
