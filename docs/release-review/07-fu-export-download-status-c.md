# DG07-C2-ARTIFACT-STATUS-FU-C — independent host-only falsification

- OCP: DIALECTIC-GRID-20261121-DG07-C2-ARTIFACT-STATUS-FU-20261121-6F3547
- Parent: DIALECTIC-GRID-DG07-EXPORT-FAILURE-DOWNLOAD-20261121-C2-20261121-AEEFEE
- Isolated worktree: /home/user/.ws-bridge/worktrees/dialectic-grid-971b3a26
- Baseline: 25b4265de3afcd0847f22a4fe389b73e6662857a
- Candidate: 7f07e440acdb1cd5dc9b975ec1f69b23424e27e5
- web/app.mjs SHA256 (both pins): f6589b733e18a1b4907f09e442f03dbff37cafd0f708af7cead8ccb536995dc4
- tests/07-export-download-status-c.mjs SHA256: 658541dbc3659159852c3acdea3c3dda080edac323bd210e6d7bb11c4733199d
- Native verification: node --test tests/07-export-download-status-c.mjs — 12 pass, 0 fail.

## Findings by observable domain

| Case | User status | DOM anchor | Object URL | Synthetic persisted artifact | Analysis report sink |
|---|---|---|---|---|---|
| Successful JSON/Markdown click | success | removed | deferred revoke | new artifact | same object |
| Ignored click | **false success** | removed | deferred revoke | previous artifact retained | same object |
| click throws | old status | **leaked** | **leaked** | previous retained | same object |
| remove throws after accepted click | old status | **leaked** | **leaked** | new artifact | same object |
| setTimeout throws after accepted click | old status | removed | **leaked** | new artifact | same object |
| no report | unchanged | none | none | previous retained | null |
| JSON/Markdown serializer throws | old status | none | none | previous retained | same object |
| URL allocation throws | old status | none | none | previous retained | same object |
| append throws | old status | none | **leaked** | previous retained | same object |

The synthetic click acceptance model is an observation seam, not a real browser download proof: browser download-policy rejection, prompt dialogs, disk errors, and persistence cannot be established host-only. The app calls status after its synchronous helper finishes and does not observe durable download persistence. The callbacks lack try/finally cleanup on earlier exceptions. JSON and Markdown have distinct filenames and content types; their error paths share the helper but converters can fail independently.

## Follow-up prompts

- prompt-queue/dg07-c2-status-fu-c-dom-order-20261121.md
- prompt-queue/dg07-c2-status-fu-c-artifact-replacement-20261121.md
- prompt-queue/dg07-c2-status-fu-c-payload-integrity-20261121.md

Fleet preflight: chatgpt-ops status returned operator.admission.allowed=false, reason='no free abc window'; five live windows at 16/16 tabs each, 33 running OCP tasks. Do not force delivery or expand fleet.

First actual native dispatch attempt: `chatgpt-ops run prompt-queue/dg07-c2-status-fu-c-dom-order-20261121.md --project dialectic-grid --priority 75` returned exit 1: `ABC RPC remote error: fleet chatgpt/3 requires 1 safe target removals to heal window 774438112 but only 0 non-active targets are proven recyclable; refusing destructive mutation`. This is a fail-closed physical fleet constraint. No alternate browser/transport was attempted; three ready-to-run distinct prompt files are preserved. The first attempt may have admitted an OCP record, but it was not delivered; reconcile its exact identity before retry.
