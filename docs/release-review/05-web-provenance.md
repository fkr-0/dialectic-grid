# Lane 05: Browser provenance release review

OCP: `DIALECTIC-GRID-05-WEB-PROVENANCE-20261120-1B1F4F`  
Branch: `agent/dg-040-web-provenance`  
Base: `25b4265de3afcd0847f22a4fe389b73e6662857a` (matches planning baseline)  
Original checkout: not modified; untracked `bridge.yml` preserved. Isolated worktree initially clean at detached base. No push, tag, deploy, network realm or merge.

## Findings and decisions

1. Imported audit records previously accepted unexpected `change` fields even though top-level audit fields were exact. Changed to strict per-kind record grammar on both append and verify; unknown kinds rejected. This removes unsigned record extensions and ambiguous interpretation.
2. Imported documents, grids, and cells previously ignored extra fields. All three are now exact-shape validated before acceptance. Import failures are transactional because workspace construction happens only after complete validation/replay.
3. A validly rehashed `create-grid` audit payload could start with revision other than zero or populated cells. Replay now requires revision zero and empty initial cells.
4. Markdown export previously copied arbitrary cell text into document structure: an attacker-controlled `##` heading or table/fence could impersonate provenance sections. Title syntax is escaped; populated cell text is rendered as indented literal blocks, retaining line breaks. JSONL emits one verified JSON record per accepted mutation.
5. No-op edits and same-size resizes remain unaudited. Rejected resize (including destructive shrink), malformed metadata, invalid index and corrupted import do not change the workspace.

## Malicious/negative corpus

`tests/web_provenance_release.mjs` covers dimension values `0`, `24+1`, fractional, `NaN`, `Infinity`; blank author, invalid timestamp, out-of-range cell, no-op edit/resize, populated-cell shrink; extra `document`, `grid` and `change` fields; altered creation revision and initial cell; wrong chain tip; unsupported standalone audit insert; Unicode content; v1/v2 resize distinction; forged Markdown heading, table and fence. Each rejected local mutation is checked against snapshot/provenance count. Every accepted create/edit/resize has exactly one record and round trips the hash tip.

## Test evidence

| Command | Exit | Result |
| --- | ---: | --- |
| `node --test tests/web_provenance_release.mjs` (initial) | 1 | Test assertion wrongly expected unescaped title; fixed test, not product regression |
| `node --test tests/web_*.mjs` | 0 | 28/28 pass including four new tests |
| `cargo fmt --all -- --check` | 0 | clean |
| `cargo check --all-targets` | 0 | clean |
| `cargo clippy --all-targets --all-features -- -D warnings` | 0 | clean |
| `cargo test --all-targets -- --test-threads=1` | 0 | all targets passed, serial execution |

## Trust limitations and integration seam

- SHA-256 chained audit proves internal consistency, **not authentication**: a party able to rewrite a document and recompute every hash can forge its history. Do not advertise it as a signature or remote identity proof.
- `exportedAt` is informational and not included in the chain. Existing timestamp validation accepts `Date.parse`-compatible strings rather than canonical UTC-only ISO. Changing canonical form would require a compatibility policy for historic exports.
- Grid contents are bounded to 24×24 cells and 4,000 UTF-16 units per field, but audit history grows without a configured maximum. Large valid imports can exhaust browser memory/CPU during cloning/hashing/replay; release integrator should agree on byte/record budgets and file-picker preflight.
- **UI seam, `web/app.mjs` (outside ownership):** Catch and surface `GridWorkspace.importDocument`, `verify`, `exportJson`, `exportAuditJsonl`, and `exportMarkdown` errors as a non-destructive, actionable status indicating invalid provenance; never replace an active workspace before verified import resolves. Cover file read/JSON parse errors and preserve the current workspace on failure. No app edit made here.
- Header/Markdown escaping is intended for Markdown text consumers, not an HTML sanitizer. Any Markdown-to-HTML renderer must disable raw HTML or sanitize output separately.

## Follow-up candidates (independent read-only verification)

1. `DG05-FU-MALICIOUS-CORPUS-20261120-A2`: independent bounded property-based mutation corpus of import/replay grammar; read-only `web/core.mjs`, own separate test file or evidence report; demonstrate any surviving forgery other than known unsigned SHA-256 limitation; run Node regression and provide exact seeds. (Original `...-A` catalog identity was accidentally allocated with empty content and rejected replacement with an identity conflict; do not dispatch that empty entry.)
2. `DG05-FU-UI-ERROR-SEAM-20261120-B`: read-only inspect `web/app.mjs` and existing browser tests, deliver minimal app-owned corrective patch proposal plus reproducible import failure UI scenario. Do not edit `web/app.mjs` or shared tests; do not execute live browser/network.
3. `DG05-FU-EXPORT-BUDGET-20261120-C`: independent local-only audit of worst-case JSONL/Markdown export size, Unicode, timestamp parsing and deterministic canonicalization; own verification report, no production edits, include quantitative memory/CPU/size observations and compatibility risks.

All three nonempty prompts were admitted to the canonical OCP queue through `chatgpt-ops task add` (exit 0, state `queued`). Explicit `chatgpt-ops task dispatch ID --json` results:

| Task suffix | Dispatch | Evidence |
| --- | --- | --- |
| `...-A2` | exit 0, running | attempt `91e876099a5a4a0d8333123d038ccea2` |
| `...-B` | exit 0, running | attempt `c7e160f39d8c4114850395dfb3772c3b` |
| `...-C` | exit 1, still queued | `chatgpt-native: dispatch admission lock is busy`; `chatgpt-ops task show` confirmed queued, no receipt |

No retry or alternate route was used to bypass the busy admission lock. The queued prompt is durable and requires normal operator scheduling.

Merge order: after Lane 05 tests/review, merge this branch after any concurrent release changes touching `web/core.mjs`; app UI seam belongs to its owner/integrator, not this branch.
