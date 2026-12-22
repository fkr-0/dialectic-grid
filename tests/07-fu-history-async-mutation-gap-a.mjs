// Host-only deterministic evaluation of the pinned app handler source. No browser/npm/network.
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
const source = readFileSync(new URL("../web/app.mjs", import.meta.url), "utf8");
function between(start, end) {
  const a = source.indexOf(start), b = source.indexOf(end, a + start.length);
  assert(a >= 0 && b > a, "pinned source markers");
  return source.slice(a, b);
}
const handlers = [
  between("function invalidateAnalysis()", "async function runAnalysis()"),
  between("function exportAnalysisJson()", "function cellLabel("),
  between("async function saveCell(", "async function exportGrid()"),
  between("async function resizeGrid()", 'async function importGrid('),
  between("async function importGrid(", '$("#create-form")'),
].join("\n");
function gate() { let resolve, reject; const promise = new Promise((a,b) => {resolve=a;reject=b;}); return {promise,resolve,reject}; }
function harness(kind) {
  const exported=[], calls=[], elements = new Map();
  const el = (key) => {
    if (!elements.has(key)) elements.set(key, {value: key==="#rows"?"2":key==="#columns"?"2":"actor", files:[], dataset:{}, disabled:false});
    return elements.get(key);
  };
  let grid={revision:0,rows:1,columns:1,cells:[{thesis:"old",antithesis:"",synthesis:""}]};
  const pending=gate();
  const env={
    analysisReport:{revision:0}, selectedIndex:0, $:el, importInput:el("#import-file"),
    editorValues:()=>({thesis:"new",antithesis:"",synthesis:""}),
    multiplayerActive:()=>false, status:(...args)=>calls.push(["status",...args]),
    render:()=>calls.push(["render"]), renderAnalysis:()=>calls.push(["renderAnalysis"]),
    persistAndStatus:async()=>calls.push(["persist"]), syncSetupFields:()=>{},
    download:(name,data)=>exported.push({name,data,revision:grid.revision}),
    analysisReportToJson:r=>JSON.stringify(r),analysisReportToMarkdown:r=>String(r.revision),
    workspace:{
      snapshot:()=>({...grid,cells:grid.cells.map(x=>({...x}))}),
      editCell:async()=>{const changed=await pending.promise;if(changed){grid.revision++;grid.cells[0].thesis="new";}return changed;},
      resize:async()=>{const changed=await pending.promise;if(changed){grid.revision++;grid.rows=2;grid.columns=2;}return changed;},
    },
    GridWorkspace:{importDocument:async()=>{await pending.promise;return {snapshot:()=>({...grid,revision:9}),revision:9};}},
    hasDraft: () => false, confirmReplace: () => true, loadedCell: null,
    JSON, Number, Math
  };
  Object.assign(env, new Function("env", "with(env){"+handlers+";return {saveCell,resizeGrid,importGrid,exportAnalysisJson,exportAnalysisMarkdown,invalidateAnalysis}}")(env));
  // Handler closures resolve analysisReport through env, not a copy.
  const exportNow=()=>{env.exportAnalysisJson();return exported.at(-1)};
  const begin=()=>kind==="edit"?env.saveCell({preventDefault(){}}):kind==="resize"?env.resizeGrid():env.importGrid({text:async()=>JSON.stringify({schema:"stub"})});
  return {env,grid,pending,exported,calls,exportNow,begin};
}
const cases=[];
async function test(name,fn){await fn();cases.push(name);console.log("PASS",name);}
for(const kind of ["edit","resize","import"]){
  await test(kind+": pending provenance still exports old analysis",async()=>{
    const h=harness(kind), task=h.begin();const result=h.exportNow();
    assert.equal(result.data,'{"revision":0}');h.pending.resolve(true);await task;
  });
  await test(kind+": after successful completion old analysis is invalidated",async()=>{
    const h=harness(kind), task=h.begin();h.pending.resolve(true);await task;
    assert.equal(h.env.analysisReport,null);assert.equal(h.exportNow(),undefined);
  });
}
await test("edit: rejection preserves old report after handler error",async()=>{
 const h=harness("edit"), task=h.begin();h.pending.reject(new Error("audit failure"));await task;
 assert.equal(h.exportNow().data,'{"revision":0}');
});
await test("resize: no-op preserves old report",async()=>{
 const h=harness("resize"), task=h.begin();h.pending.resolve(false);await task;
 assert.equal(h.exportNow().data,'{"revision":0}');
});
await test("edit: report export after linearization before invalidate via queued microtask",async()=>{
 const h=harness("edit"),task=h.begin();let mid;
 queueMicrotask(()=>{h.grid.revision=1;mid=h.exportNow()});h.pending.resolve(false);
 await task;assert.equal(mid.revision,1);assert.equal(mid.data,'{"revision":0}');
});
await test("import: file.text pending permits old export",async()=>{
 const h=harness("import"),fileGate=gate();
 const task=h.env.importGrid({text:()=>fileGate.promise});
 assert.equal(h.exportNow().data,'{"revision":0}');
 fileGate.resolve(JSON.stringify({schema:"stub"}));await Promise.resolve();h.pending.resolve(true);await task;
});
assert.equal(cases.length,10);
console.log("RESULT",cases.length,"deterministic host-only cases");
