# DG05 post-commit import boundary: independent failure injection

- OCP identity: `DIALECTIC-GRID-DG05-UI-COMMIT-BOUNDARY-20261120-B-20261120-22AEAE`
- Inner follow-up: `DG05-FU-UI-COMMIT-BOUNDARY-20261120-B2`; parent `DG05-FU-UI-ERROR-SEAM-20261120-B`.
- Pinned planning baseline: `25b4265`; scope: read-only production and shared tests, host-only.
- Related owner report: [05-ui-seam.md](05-ui-seam.md). This report exclusively examines **after-assignment failure classification**, not malformed import grammar, audit integrity or analysis-export handling.

## Source boundary

`web/app.mjs:711-730` contains one `try/catch` spanning parse, awaited `GridWorkspace.importDocument` (line 719), assignment to `workspace` (line 719), selection reset (720), `syncSetupFields` (721), `render` (722), `invalidateAnalysis` (723), and awaited `persistAndStatus` (724). Any exception reaches `status("Import rejected: ...")` (726), and the `finally` clears input (728). Crucially, no rollback follows assignment.

- `syncSetupFields` at 477-482: snapshot plus three DOM field assignments.
- `render` at 509 onward: snapshot, DOM updates and `renderAudit` / `loadEditor`; errors can arise from missing DOM elements, operations on detached nodes or injected DOM failures.
- `invalidateAnalysis` at 434-437: sets `analysisReport = null` *before* calling `renderAnalysis`. A thrown DOM operation therefore can leave analysis invalidated without a refreshed display.
- `persistAndStatus` at 493-499: normally absorbs `localStorage` / `exportJson` failure through `persistWorkspace` (484-491), returns a **non-rejection info message**; only an unexpected rejection, status DOM exception or injected failure escapes to import catch. Do not claim ordinary quota denial is misreported as rejection.
- `status` at 28-32 itself writes DOM and may throw, including inside the catch; this secondary failure is outside the controlled four injections.

## Reproducible host-only injection

Execute from repository root; no file is written. This extracts the unmodified handler text and injects four external callbacks; replacing the two assignment targets with `state` is the sole harness adaptation to make committed state observable.

```sh
node --input-type=module -e '
import fs from "node:fs";
const src=fs.readFileSync("web/app.mjs","utf8");
const code=src.slice(src.indexOf("async function importGrid(file) {"),src.indexOf("\n$(\"#create-form\")"));
const cases=["syncSetupFields","render","invalidateAnalysis","persistAndStatus"];
for(const fail of cases){
 const log=[];const state={workspace:{tag:"old"},selectedIndex:7};
 const status=(message,kind)=>log.push(["status",kind,message]);
 const calls=Object.fromEntries(cases.map(name=>[name,()=>{log.push(["call",name]);if(name===fail)throw Error("synthetic "+name)}]));
 const importInput={value:"chosen.json"};
 const GridWorkspace={importDocument:async()=>({tag:"verified"})};
 const fn=new Function("state","status","calls","importInput","GridWorkspace","multiplayerActive",`
 const {syncSetupFields,render,invalidateAnalysis,persistAndStatus}=calls;
 ${code.replaceAll("workspace = await GridWorkspace.importDocument(document)","state.workspace = await GridWorkspace.importDocument(document)").replaceAll("selectedIndex = 0","state.selectedIndex = 0")}
 return importGrid;
 `)(state,status,calls,importInput,GridWorkspace,()=>false);
 await fn({text:async()=>JSON.stringify({valid:true})});
 console.log(JSON.stringify({fail,workspace:state.workspace.tag,selection:state.selectedIndex,input:importInput.value,status:log.find(x=>x[0]==="status"),calls:log.filter(x=>x[0]==="call").map(x=>x[1])}));
}
'
```

Observed on Node v26.13.1 (exit 0), summarized without dropping relevant outputs:

| Failure | Invoked callbacks before error | Workspace | Selection | Input | Status kind/text |
| --- | --- | --- | --- | --- | --- |
| syncSetupFields | syncSetupFields | verified | 0 | empty | error / Import rejected: synthetic syncSetupFields |
| render | syncSetupFields, render | verified | 0 | empty | error / Import rejected: synthetic render |
| invalidateAnalysis | syncSetupFields, render, invalidateAnalysis | verified | 0 | empty | error / Import rejected: synthetic invalidateAnalysis |
| persistAndStatus | all four | verified | 0 | empty | error / Import rejected: synthetic persistAndStatus |

This demonstrates the *actual handler catch boundary* under synthetic callback failures, not a full DOM implementation; mock `importDocument` returns a marked object rather than running the core verifier. Core verification behavior is independently documented in `05-ui-seam.md`. The harness guarantees assignment before injection by running the original control flow.

## Minimal app-owner patch proposal (not applied)

Owner: **web app UI owner**; allowed edit: `web/app.mjs` and a new dedicated host DOM-stub test file. No changes to `web/core.mjs`, audit replay, import grammar or shared tests from this follow-up.

1. Keep the connected-room guard, parse and awaited `GridWorkspace.importDocument` in a preparation `try/catch`; return after displaying `Import rejected: ...` only for these pre-commit failures. Keep input clearing in `finally` (one outer finally or equivalent).
2. After verification, commit via `workspace = imported; selectedIndex = 0`, then guard `syncSetupFields`, `render`, `invalidateAnalysis`, and `persistAndStatus` independently of validation. On any post-commit exception show `Import applied, but UI update failed: ...` (or precise phase) and *never* `Import rejected`. Do not silently roll back: the previous grid may no longer be displayed, and rollback itself could throw.
3. Preserve normal `persistAndStatus` behavior: local-storage denial yields an informational portable-export warning, not a rejection. If status display itself fails, a non-throwing fallback or explicit detectable error is advisable; do not mask the original exception.
4. Consider making the post-commit phase list observable for retry/re-render, but do not expand this minimal fix into a data-layer transaction redesign.

**Exact acceptance tests** for app owner:
- Parse failure and core rejection: old workspace reference/selection unchanged; `Import rejected`; file input cleared; none of the four post-commit callbacks run.
- For each of four synthetic post-commit exceptions: new verified workspace reference retained, selection 0, input cleared; a non-rejection post-commit error, with original phase message; no misleading successful persistence claim.
- A normal import: all four callbacks in expected order, success status, recovery updated.
- `localStorage.setItem` throws: import still applied; `Local recovery unavailable` info status, not rejection (a separate case from an injected `persistAndStatus` rejection).
- `renderAnalysis` throws within `invalidateAnalysis`: analysis report invalidated; committed workspace retained; explicitly surfaced UI failure.
- Subsequent clean `render()` and retry import remain possible, with no second click blocked by stale file selection.
- Room-connected guard: file is not read, no workspace replacement.
- All tests run host-only without live browser/network.

## Three independently owned follow-up prompts

The following prompts are nonoverlapping with this document and with existing parser-matrix/analysis-export follow-ups. Dispatch only via canonical `chatgpt-ops`/ABC; do not represent prompt creation as a completed worker result.

### FU-CB-1: DOM commit-phase classification oracle

Identity: `DG05-FU-COMMIT-PHASE-ORACLE-20261120-C1`. Owner: independent UI test verifier. Read `web/app.mjs` and `05-commit-boundary.md`; own only `docs/release-review/followups/05-commit-phase-oracle.md`. Build host-only instrumented DOM-stub matrix for parse/core failure versus each of the four post-commit callbacks. Document command, stdout, exact source locations, and success/failure classification; do not modify production/shared tests. Cross-check baseline `25b4265` and avoid grammar fuzzing (parser-matrix owns that).

### FU-CB-2: persistence and status escalation oracle

Identity: `DG05-FU-PERSIST-STATUS-ORACLE-20261120-C2`. Owner: independent persistence reviewer. Read `web/app.mjs` and `05-commit-boundary.md`; own only `docs/release-review/followups/05-persist-status-oracle.md`. Inject `localStorage.setItem` denial, `workspace.exportJson` rejection, status-element setter exception, and unexpected `persistAndStatus` rejection. Prove which failures are swallowed and whether error reporting itself can throw; report exact bounded host-only command/stdout and minimal UI-owner patch. No source/shared tests, no browser/network.

### FU-CB-3: committed UI recovery and second-import oracle

Identity: `DG05-FU-POST-COMMIT-RECOVERY-20261120-C3`. Owner: independent UI lifecycle reviewer. Read `web/app.mjs` and `05-commit-boundary.md`; own only `docs/release-review/followups/05-post-commit-recovery.md`. Host-only stub: inject a failure in render or invalidateAnalysis after commit, then perform a clean render / second import and measure selectedIndex, fields, audit, report state and input reset. Give reproducible command/output and acceptance criteria for app owner, no production/shared tests, no browser/network.

Each follow-up must retain the parent task identity and copy the dispatch prompt's mandatory recursive delegation contract and special campaign rule verbatim, subject to physical fleet capacity and no duplicate dispatch. Worker receipts are not proof of passed tests.
