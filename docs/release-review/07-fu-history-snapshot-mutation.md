# DG07 history snapshot mutation — host-only result
OCP: DIALECTIC-GRID-07-FU-REPORT-HISTORY-IDENTITY-MUTATION-PROMPT-20261121-B17F45
Parent: DIALECTIC-GRID-DG07-REPORT-SINK-FU-HISTORY-IDENTITY-20261120-C-20261120-51A822

Run: node docs/release-review/07-fu-history-snapshot-mutation.test.mjs
Fixed timestamp; exact versions loaded with read-only git show. JSON and Markdown exports compared to unmutated control; SHA256 emitted for every case.

| Case | 25b4265 | 7f07e44 |
|---|---|---|
| title mutated after resolution | equal | equal |
| revision mutated after resolution | equal | equal |
| cell thesis mutated after resolution | equal | equal |
| cell alias mutated after resolution | equal | equal |
| cells array appended after resolution | equal | equal |
| raw advisory mutated after resolution | equal | equal |
| provider mutates passed localReport during callback | DIFFERENT | DIFFERENT |
| snapshot and advisory mutated while provider awaits | DIFFERENT | DIFFERENT |

Observed: both versions 8 cases, 6 stable, 2 different. Unmutated JSON SHA256 5747d8a828d311bd0e7cba176b3183b0499e38b8cf4565d606f30a4517fe772a; Markdown 3bc3fc238fc66efaf4878303f54ac255c0fffa05da917f1f4b7fd56a168275d2.
Provider localReport mutation JSON d3da60fdf1dfa5d15b32f4d024cfd1b7bc1e05247bc83f83f2be6443c629475d; Markdown a54e70b20fff42fddba5ef44ff7c309836d80c9da66031d200eb1a1f04a3462b.
Pending-provider mutation JSON aef1dfba33c0fa6260359cdb6f9df82dbce993740e58550a19d1e5b18b551400; Markdown 630bcac88bf348b5ba794bbf0f2564561a1487caede6d1d408e4b4ffa64ac29a.

Observed source boundary: analyzeGrid builds the report, hands its reference as localReport to provider.analyze, then sanitizes the provider response after await. This explains the vulnerable localReport alias. The pending case changes both snapshot and advisory, so attribution is NOT proven; independent split tests are delegated. Post-resolution changes of the input objects appear isolated, but returned report itself is mutable. UI report-history sink behavior remains untested; avoid duplicate sink scheduling.

No implementation edits, browser, GPU, npm, devices, endpoint, Git network, CI, push, deployment or destructive cleanup.
