# DG07 provider snapshot alias — independent host-only follow-up

OCP: DIALECTIC-GRID-20261121-02-SNAPSHOT-ALIAS-4D20D5-20261121-53B574
Parent: DIALECTIC-GRID-07-HISTORY-MUTATION-PROVIDER-REPORT-ALIAS-20261121-4D20D5

## Reproduce

    node tests/dg07_provider_snapshot_alias_fu.mjs

No browser, npm, network, devices, or source modifications. Test uses git show of pinned original source and dynamically imports each immutable revision. SHA-256 is calculated on exact source text, deterministic JSON.stringify(report), and deterministic synthetic Markdown constructed from the report (NOT app exportAnalysisMarkdown).

| Revision | web/analysis.mjs SHA-256 |
|---|---|
| 25b4265de3afcd0847f22a4fe389b73e6662857a | 9d6b96d5474416766125f3b5e5e25a5873a73a0c125e8086223b1c60afc5466c |
| 7f07e44 (7f07e440acdb1cd5dc9b975ec1f69b23424e27e5) | 3a2ac5de0c09c6eff436cbce2c9cb14a33b636e84c15d2dc3fa3517054ec57e9 |

## Source evidence

- web/analysis.mjs:57-72 validates snapshot structure, but does not detach aliases or freeze nested objects.
- web/analysis.mjs:482-485 consumes snapshot to produce derived cells synchronously.
- web/analysis.mjs:499-505 copies primitive grid metadata; :520-523 stores derived cells in mutable report.
- web/analysis.mjs:525-528 passes exact original snapshot and mutable report to provider.analyze; :529-536 sanitizes result and returns same report.
- tests/web_analysis_release.mjs:5-8 uses shallow Object.freeze on outer snapshot while cells remain mutable; that is not proof of nested immutability.

## Eight deterministic cases and classification

| Case | Workspace mutated? | Returned report mutated? | JSON SHA-256 | Synthetic Markdown SHA-256 |
|---|---|---|---|---|
| nested-cell | yes | no | 0eca4e9de33835d947b0b05504173febd0680f2662a2e1f1a469214a2acfb80b | 0915bf9082f8df13be3c246f8c85143a5b28c12a675a13d3c4fbdbde526409bd |
| metadata-nested | yes | no | 0eca4e9de33835d947b0b05504173febd0680f2662a2e1f1a469214a2acfb80b | 0915bf9082f8df13be3c246f8c85143a5b28c12a675a13d3c4fbdbde526409bd |
| title-revision | yes | no | 0eca4e9de33835d947b0b05504173febd0680f2662a2e1f1a469214a2acfb80b | 0915bf9082f8df13be3c246f8c85143a5b28c12a675a13d3c4fbdbde526409bd |
| cells-replacement | yes | no | 0eca4e9de33835d947b0b05504173febd0680f2662a2e1f1a469214a2acfb80b | 0915bf9082f8df13be3c246f8c85143a5b28c12a675a13d3c4fbdbde526409bd |
| local-report-cell | no | yes | 45b8ce752c8b5176cba17746aafd7cb50552cfc8ddcd53cff5f65d3f2bbbb0e5 | 6bdc779a1a38a34a374f40a4f30dcc4d0c4a0603379aaa58586c8828ff5efb54 |
| local-report-grid | no | yes | 2241ca99fa90292dec036516e0038adae9be4a40eb4ab8006895fa26366d616b | d4ccfef270be8bd2b81c98a5c84973e87fea35081a2e4a5c3f3e54a3fb24efe0 |
| deep-frozen-snapshot | no | no | 0eca4e9de33835d947b0b05504173febd0680f2662a2e1f1a469214a2acfb80b | 0915bf9082f8df13be3c246f8c85143a5b28c12a675a13d3c4fbdbde526409bd |
| cloned-snapshot | no | no | 0eca4e9de33835d947b0b05504173febd0680f2662a2e1f1a469214a2acfb80b | 0915bf9082f8df13be3c246f8c85143a5b28c12a675a13d3c4fbdbde526409bd |

Both revisions: 8/8 executions, identical classification and report hashes. Deep-frozen nested assignment throws TypeError caught by synthetic provider; clone isolation keeps caller workspace unchanged, though the clone itself is mutable. Snapshot mutations occur *after* local derivation, hence returned local report remains unchanged in those four cases. LocalReport mutations affect returned reference despite provider result sanitization. This is an API-level risk only; actual UI state aliasing and app-specific JSON/Markdown export are deliberately out of scope. Metadata property is synthetic extra input and demonstrates permissive input reference behavior, not an asserted application schema field.

## Mitigation hypothesis, not implemented

Pass a detached immutable snapshot plus separately detached provider-facing localReport; retain original report locally. A shallow freeze is insufficient. Additional follow-ups target nested freeze escape, report ownership and real app export seam without overlapping UI-sink work.

## Boundaries and uncertainty

No source implementation edits. No claim about real provider malice, browser state or persistence. Synthetic Markdown is not application Markdown export. Source static line references must be verified against both revisions if they diverge; tested function source hashes differ while observed behavior is identical.
