# Lane05 export failure and audit verification matrix

- Canonical OCP: `DIALECTIC-GRID-DG05-UI-EXPORT-FAILURE-20261120-B-20261120-867CE7`
- Follow-up: `DG05-FU-UI-EXPORT-FAILURE-20261120-B3`; parent `DG05-FU-UI-ERROR-SEAM-20261120-B`.
- Pinned HEAD: `25b4265de3afcd0847f22a4fe389b73e6662857a`.
- Host-only static/Node verification. No browser, network, production code or shared tests changed.
- Companion: [05-ui-seam.md](05-ui-seam.md). This report owns the **export** matrix; it does not own the parent report's import commit boundary or parser matrix.

## Source map and observed semantics

| Path | Serialization and validation | Error delivery | Outcome on synchronous download error |
| --- | --- | --- | --- |
| Grid JSON, `web/app.mjs:659-665` | `GridWorkspace.exportJson` → `exportDocument` → `verify` → audit hash/chain and full grid replay (`web/core.mjs:257-271`) | Awaited inside `try/catch` | Caught; status is error; no success status |
| Audit JSONL, `web/app.mjs:668-674` | `exportAuditJsonl` → `AuditTrail.jsonl` → `AuditTrail.verify` (`web/core.mjs:148-169,273-275`) | Awaited inside `try/catch` | Caught; status is error; no success status |
| Grid Markdown, `web/app.mjs:677-684` | `exportMarkdown` first calls full `GridWorkspace.verify` (`web/core.mjs:277-279`) | Awaited inside `try/catch` | Caught; status is error; no success status |
| Analysis JSON, `web/app.mjs:459-463` | `analysisReportToJson` checks schema and JSON.stringify (`web/analysis.mjs:643-646`) | **No catch** | Exception escapes event callback; prior status remains |
| Analysis Markdown, `web/app.mjs:465-469` | `analysisReportToMarkdown` schema-checks and dereferences report fields (`web/analysis.mjs:648+`) | **No catch** | Exception escapes event callback; prior status remains |
| Local recovery, `web/app.mjs:484-490` | `exportJson` and `localStorage.setItem` | Caught and converted to `false` | `persistAndStatus` emits info warning, not success for persistence |

`download()` at `web/app.mjs:314-324` constructs Blob, calls `URL.createObjectURL`, appends anchor, clicks, removes and schedules revocation. Exceptions in any of these steps propagate. There is no `finally` to revoke a successfully allocated URL or remove the anchor on a later failure. In particular, a failed `link.click()` can strand an attached anchor and object URL. Success status means **click returned**, not that a file actually reached disk; the platform download is not acknowledgement-capable.

**Audit semantics:** An internally valid hash-linked trail does *not* prove that the in-memory grid equals replayed provenance. `GridWorkspace.verify` performs this additional comparison, but `exportAuditJsonl` does not. Therefore `Verified provenance JSONL exported.` at `web/app.mjs:671` is supportable only as trail verification; it is misleading if interpreted as full workspace verification. No claim that UI-created valid workspaces normally diverge: this is a distinct validation contract, not a demonstrated normal-state exploit.

## Host reproduction and exact observations

Run from `/home/user/code/dialectic-grid`:

```sh
git rev-parse HEAD
node --test tests/web_core.mjs
node --input-type=module -e 'import {GridWorkspace} from "./web/core.mjs"; import {analysisReportToJson,analysisReportToMarkdown} from "./web/analysis.mjs"; const w=await GridWorkspace.create(); for(const [name,fn] of [["grid",()=>w.exportJson()],["audit",()=>w.exportAuditJsonl()],["markdown",()=>w.exportMarkdown()]]) console.log(name,typeof(await fn())); for(const [name,fn] of [["analysis-json",()=>analysisReportToJson({schema:"invalid"})],["analysis-md",()=>analysisReportToMarkdown({schema:"invalid"})]]) {try {fn();console.log(name,"accepted")}catch(e){console.log(name,e.name,e.message)}}'
```

Observed: HEAD `25b4265de3afcd0847f22a4fe389b73e6662857a`; `tests/web_core.mjs` **24 passed, 0 failed**. Node output:

```text
grid string
audit string
markdown string
analysis-json Error unsupported analysis report
analysis-md Error unsupported analysis report
```

These invoke real core/analysis serializers. The claim about DOM click/download failure follows the exact handler/control-flow inspection, **not** a browser execution or an injected DOM test. Current test suite does not assert Blob/URL/anchor failure status or cleanup, nor persistence quota errors.

## App-owner patch proposal (not applied)

Owner: web UI (`web/app.mjs` and a **new dedicated Node DOM-stub test** only). Avoid editing `web/core.mjs`, generic shared tests, or the parent import report.

1. Replace `download` with cleanup-safe implementation: create Blob and URL; wrap anchor append/click in `try`, and in `finally` remove anchor if created and schedule `URL.revokeObjectURL(url)` whenever URL creation succeeded. If `setTimeout` throws, revoke immediately and rethrow or report the cleanup error without masking a preceding click error. Avoid claiming delivery acknowledgement.
2. Wrap `exportAnalysisJson` and `exportAnalysisMarkdown` in `try/catch` exactly as the grid handlers: `try { download(...); status("... exported.", "good"); } catch (error) { status(`Analysis export failed: ${error.message}`, "error"); }`. Keep early return when no report. Do not clear the report on export failure.
3. Give each of `exportGrid`, `exportAudit` and `exportMarkdown` a format-specific failure prefix, e.g. `Grid JSON export failed: ...`, so status never silently inherits an older success message and failures can be diagnosed. Use `status(..., "error")`, with `textContent` (already present at `web/app.mjs:34+`) to avoid HTML interpolation.
4. Change successful audit status to `Verified audit chain JSONL exported.` pending independent core-owner decision. If the product requires *full replay verification* before JSONL delivery, propose separately that core owner call `await this.verify()` from `GridWorkspace.exportAuditJsonl`; that is a contract change, **not** owned by this UI follow-up.
5. Keep local-recovery persistence failure nonfatal and visible; a successful portable export is independent of `localStorage` availability.

### Dedicated app-owner regression acceptance

- Inject throwing `URL.createObjectURL`, `document.createElement`, `body.append`, `anchor.click`, and `setTimeout`; each exposed export control must show error and not emit success.
- After `anchor.click` throws, anchor removed and URL revoked eventually (or immediately on timer failure). The original download exception must remain observable.
- Inject rejected `workspace.exportJson` / `exportAuditJsonl` / `exportMarkdown`: exactly one error status, no click.
- Inject invalid analysis schema and a cyclic *correct-schema* report into JSON serializer: catch and show `Analysis export failed`; no stale success; Markdown malformed-report dereference similarly caught.
- Inject `localStorage.setItem` quota/security exception: portable grid remains available, warning says local recovery unavailable, no false persistence claim.
- Assert one full-replay verifier vs one audit-only verifier distinction; avoid claiming that JSONL can be imported as a grid document.
- No network/browser dependency; tests should run with Node DOM stubs.

## Distinct follow-up ownership

- **UI failure injection**: app owner, `web/app.mjs` plus dedicated UI DOM-stub tests; serialization/download/status paths only, not import commit boundary.
- **Core provenance policy**: independent verifier, read-only `web/core.mjs` matrix deciding chain-only vs full-replay JSONL contract and a proposed core-owner patch; no UI edits.
- **Persistence/cleanup seam**: independent reviewer, host-only Node stub for quota error and anchor/URL resource cleanup; deliver findings and exact test proposal, no production edits.

No production patch landed in this lane. The three follow-ups are distinct from the parent `05-ui-seam.md` import/parser work.
