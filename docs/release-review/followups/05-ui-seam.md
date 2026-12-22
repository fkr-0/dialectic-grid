# Lane05 UI import/export error seam — host-only review

- OCP: `DG05-FU-UI-ERROR-SEAM-20261120-B`
- Baseline: `25b4265de3afcd0847f22a4fe389b73e6662857a`
- Scope: `web/app.mjs`, `web/core.mjs`, `web/index.html` read-only. No browser/network.
- Owner of proposed implementation: **web app UI owner**, not Lane05 audit/core owner.

## Verified behavior

1. `web/index.html:27` accepts JSON document files, not standalone audit JSONL. The `#import-trigger` opens that input.
2. `web/app.mjs:711-730`: when room-connected, import refuses and clears input. Otherwise `file.text()` → `JSON.parse()` → awaited `GridWorkspace.importDocument()`; the assignment to `workspace` happens **only after complete validation**. JSON parse and audit rejection propagate to `catch` as `Import rejected: <error.message>`; input cleared in `finally`. On rejection before assignment the active grid and current selection remain unchanged; no storage write or render occurs.
3. `web/core.mjs:197-206`: supported schema, grid shape, audit record fields/hash/chain, chain tip and deterministic replay must pass before returning a new workspace. No partial import return.
4. `web/app.mjs:659-684`: grid JSON, audit JSONL and Markdown export await their respective core method inside `try/catch`. `exportJson` and Markdown call `workspace.verify()`; audit JSONL calls `AuditTrail.jsonl()` which verifies audit hashes, **but does not independently verify grid-to-audit replay**. Thus UI's message “Verified provenance JSONL” means trail verification, not full current grid-state verification. `download()` exceptions also reach the catch.
5. `web/app.mjs:459-469`: analysis JSON/Markdown export controls have no `try/catch`. Synchronous serialization/download failure escapes the click handler, leaves previous status intact. This is a distinct app-owner error seam.
6. `web/app.mjs:718-727`: assignment occurs before `syncSetupFields()`, `render()`, `invalidateAnalysis()`, and persistence. If an unexpected DOM/render exception occurs after assignment, the UI reports “Import rejected” despite already replacing the workspace; rollback is absent. This is a conditional failure path, not reproduced in normal host tests.
7. `web/app.mjs:775-791`: invalid local recovery leaves storage untouched and boots a fresh default workspace, reporting the error. Export failure after successful import may degrade persistence via `persistAndStatus`, not reject an otherwise verified import.

## Reproduction (Linux host only)

From `/home/user/code/dialectic-grid` at the pinned baseline:

```sh
git rev-parse HEAD
node --test tests/web_core.mjs
node --input-type=module -e 'import {GridWorkspace} from "./web/core.mjs"; const w=await GridWorkspace.create(); const good=await w.exportDocument(); for(const [name,text] of [["malformed","{"],["tampered",JSON.stringify({...good,chainTip:"bad"})]]) {try {const parsed=JSON.parse(text);await GridWorkspace.importDocument(parsed); console.log(name,"accepted")}catch(e){console.log(name,"Import rejected: "+e.message)}} console.log("baseline",w.chainTip===good.chainTip)'
```

Observed: HEAD `25b4265de3afcd0847f22a4fe389b73e6662857a`; 24/24 web core tests pass. Malformed case emits `Import rejected: Expected property name or '}' in JSON at position 1 (line 1 column 2)` (Node version-dependent parser text). Tampered case emits `Import rejected: document chain tip does not match immutable provenance`. `baseline true`. These execute the **same parse/core rejection sequence**, not the DOM click event; UI display text is established by code inspection, not a live UI run.

## Exact proposed UI-owner patch (not applied)

In `web/app.mjs`, split the preparation/commit steps so exceptions cannot mislabel a committed import. Keep a candidate variable until all validation succeeds, then install it. For robust DOM failure handling, either roll back the previous workspace/selection and re-render in a guarded rollback, or treat post-commit render failure as a distinct `Import applied but view update failed` error. Prefer the latter with a simple commit boundary and re-render recovery on next interaction; avoid pretending the import was rejected after commit.

```diff
 async function importGrid(file) {
   if (multiplayerActive()) {
     status("Leave the multiplayer room before importing another grid.", "error");
     importInput.value = "";
     return;
   }
   try {
     const document = JSON.parse(await file.text());
-    workspace = await GridWorkspace.importDocument(document);
+    const imported = await GridWorkspace.importDocument(document);
+    workspace = imported;
     selectedIndex = 0;
+    // From here, the verified import is committed. View errors are not parse/audit rejection.
     syncSetupFields();
     render();
     invalidateAnalysis();
     await persistAndStatus("Import verified against the complete provenance replay.");
   } catch (error) {
     status(`Import rejected: ${error.message}`, "error");
   } finally {
     importInput.value = "";
   }
 }
```

The above is only the minimal marker, **not sufficient by itself** to fix post-commit misreporting. App owner should put file parse/verify in its own try/catch, followed by a separately guarded view/persist phase (or introduce `let committed = false` with a conditional error string), and write a host DOM-stub test proving both phases. Suggested exact conditional in catch: `status(`${committed ? "Import applied, but UI update failed" : "Import rejected"}: ${error.message}`, "error")`; set `committed = true` immediately after assigning `workspace`. Keep original error detail, but avoid untrusted file messages being interpolated as HTML (current `textContent` is safe).

Additionally wrap both analysis export handlers in `try/catch` with `status(`Analysis export failed: ${error.message}`, "error")` and ensure no success status on a thrown download. For audit JSONL, clarify UI status to `Verified audit chain JSONL exported.` or have core owner assess whether full workspace verification is needed; do not silently alter `web/core.mjs` from app lane.

## Acceptance tests proposed for app owner

- DOM-stub/host test: malformed JSON and valid JSON with modified `chainTip` produce error status and preserve workspace identity, selection, recovery and input reset.
- Valid exported JSON imports and persists; selecting same filename twice works due to input reset.
- Synthetic render failure after a verified import must not say “Import rejected”; export failures do not emit success.
- Synchronous analysis JSON and Markdown download failures are caught and visibly reported.
- Room-connected import is blocked before reading file.
- Audit JSONL standalone file should not be advertised as importable; test that `accept` stays JSON document-only.
- No production changes in this review lane. Follow-up patch owner: `web/app.mjs` and a dedicated UI test file; core/audit owner separately approves any change to `exportAuditJsonl()`.

## Boundaries and uncertainty

No live browser was used; no actual DOM failure was injected. `GridWorkspace` constructor is public, so claims about all conceivable malicious in-memory workspaces are outside this UI import path. Node's SyntaxError prose varies by runtime. The normal import rejection path is correct; the post-commit misleading error and unguarded analysis exports are the suggested fixes.
