# DG-040 Lane 02 follow-up 1: PTY external signal and EOF independent verification

Unique work identity: DIALECTIC-GRID-02-FU-PTY-SIGNAL-20261120. Parent OCP DIALECTIC-GRID-02-TERMINAL-UX-20261120-CD5DEF. Repo dialectic-grid, pinned baseline 25b4265; candidate branch agent/dg-040-terminal-ux. Read-only, Linux host only. Verify raw-mode restoration when PTY master closes, external SIGTERM/SIGHUP are delivered, and error path of crossterm::event::read. Existing code has Drop guard but external signal may terminate without destructors. Do not edit source or original checkout. Isolated temporary PTY harness only. Produce exact reproduction, termios before/after, bounded deadlines, and narrowly scoped recommendation. Avoid false promise of restoration for SIGKILL.

Acceptance: concise evidence report with exact commands, exit status, tested/untested boundaries, no repository edits, one independent finding or falsification. Use normal projmgrauth project tooling and agent_checkpoint. No tags, push, deployment, network, or main mutation. No duplicate follow-up dispatch for the same issue; only delegate additional independent work if justified under capacity.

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
worker receipt is not completion, inspect artifacts/tests, dispatch corrective
followups and record durable checkpoints. No child may exceed the hardware safety boundaries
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
