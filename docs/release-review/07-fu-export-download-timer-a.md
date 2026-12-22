# DG07-C2-TIMER-REVOKE-FU-A — deterministic host-only evidence
- OCP identity: DIALECTIC-GRID-20261121-DG07-C2-TIMER-REVOKE-FU-20261121-9B452B
- Parent: DIALECTIC-GRID-DG07-EXPORT-FAILURE-DOWNLOAD-20261121-C2-20261121-AEEFEE
- Scope: timer queue, callback order, URL revoke, fault injection; source/main read-only.
- Pinned refs: 25b4265de3afcd0847f22a4fe389b73e6662857a and 7f07e44.
- Source SHA-256 (both refs web/app.mjs): f6589b733e18a1b4907f09e442f03dbff37cafd0f708af7cead8ccb536995dc4.
- Test command: node --test tests/07-export-download-timer-a.mjs
- Result: 18 tests, 18 passed, 0 failed (9 independent cases × 2 revisions).
- Test SHA-256: d6ad9387ef7e228c5a4ba31c9938bd3cad4cb09237f923fc102d91939bd2b529.

## State matrix
| Scenario | Visible success / exception | DOM link | Object URLs | Downloaded artifact | Report sink |
| --- | --- | --- | --- | --- | --- |
| normal before callback | function returns | removed | 1 pending | click requested; actual filesystem download unobservable in VM | unchanged |
| normal after callback | function returns | removed | 0 | click requested; actual artifact unobservable | unchanged |
| two downloads, callbacks reversed | both return | removed | 2→1→0 | two clicks requested; actual artifacts unobservable | unchanged |
| callback revoke throws | asynchronous exception | removed | 1 leaked | click already requested; persistence unobservable | unchanged |
| setTimeout throws | synchronous exception | removed | 1 leaked | click already requested; persistence unobservable | unchanged |
| click throws | synchronous exception | 1 leaked | 1 leaked | click failed; no proven artifact | unchanged |
| remove throws | synchronous exception | 1 leaked | 1 leaked | click requested; persistence unobservable | unchanged |
| append throws | synchronous exception | none attached | 1 leaked | no click | unchanged |
| createObjectURL throws | synchronous exception | none | 0 | no click | unchanged |
| duplicate callback invocation | both return in permissive mock | removed | 0; revoke invoked twice | click requested | unchanged |

## Interpretation and boundaries
Production code has no try/finally around append/click/remove/schedule and no callback exception handler. The VM deliberately simulates DOM and URL allocation, not browser downloads; the pre-existing external download artifact is neither deleted nor inspected. The local analysisReport sink is not modified by the extracted download function, although exportAnalysisJson/Markdown call status only after successful synchronous download return. No browser, device, network, CI, push or deployment executed. No source/main edits. Idempotence is an API/mock property, not an application-level guard.

## Three operator follow-ups — admission results
- Callback failure: DIALECTIC-GRID-07-TIMER-CALLBACK-EXCEPTION-FU-20261121-2D7D68; dispatch rejected: `dispatch admission lock is busy`.
- Event ordering: DIALECTIC-GRID-07-TIMER-EVENT-ORDER-FU-20261121-58D93C; dispatch rejected: `fleet chatgpt/3 requires 1 safe target removals to heal window 774438112 but only 0 non-active targets are proven recyclable; refusing destructive mutation`.
- Sink seam: DIALECTIC-GRID-07-TIMER-SINK-SEAM-FU-20261121-40B584; dispatch rejected: `fleet chatgpt/2 requires 1 safe target removals to heal window 774438110 but only 0 non-active targets are proven recyclable; refusing destructive mutation`.
- Prompt sources preserved under docs/release-review/prompts/07-timer-*.md; no forced retries, fleet mutation or manual browser fallback.
