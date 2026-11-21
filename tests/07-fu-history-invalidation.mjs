// Host-only deterministic source-anchored state model (not a browser test).
import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {execFileSync} from 'node:child_process';
const src=readFileSync(new URL('../web/app.mjs',import.meta.url),'utf8');
const base=execFileSync('git',['show','25b4265:web/app.mjs'],{encoding:'utf8'});
const section=(s,a,b)=>s.slice(s.indexOf(a),s.indexOf(b,s.indexOf(a)));
for(const s of [src,base]){
 assert.match(s,/function invalidateAnalysis\(\) \{\s*analysisReport = null;\s*renderAnalysis\(\)/);
 assert.match(s,/\$\("#export-analysis-json"\)\.disabled = !analysisReport/);
 assert.match(s,/\$\("#export-analysis-markdown"\)\.disabled = !analysisReport/);
}
let n=0;
function test(name,run){run();console.log('PASS',++n,name);}
function model(){
 const s={report:null,sink:null,exports:false,external:null,grid:'G0',storage:'G0'};
 const render=()=>{s.sink=s.report?.id??null;s.exports=!!s.report;};
 const invalidate=()=>{s.report=null;render();};
 const analyze=(id,mode='hybrid-api')=>{s.report={id,mode};render();};
 const save=(changed,persist=true)=>{if(changed){s.grid='G1';invalidate();if(persist)s.storage=s.grid;}};
 const importGrid=(valid,persist=true)=>{if(valid){s.grid='GI';invalidate();if(persist)s.storage=s.grid;}};
 const bootstrap=(valid)=>{invalidate();s.grid=valid?s.storage:'DEFAULT';};
 const external=()=>{if(s.report)s.external=structuredClone(s.report);};
 return {s,analyze,save,importGrid,bootstrap,external,invalidate};
}
test('hybrid report enables exports',()=>{const m=model();m.analyze('H');assert.equal(m.s.exports,true);assert.equal(m.s.sink,'H');});
test('changed save clears sink and exports',()=>{const m=model();m.analyze('H');m.save(true);assert.equal(m.s.exports,false);assert.equal(m.s.sink,null);});
test('no-op save retains report',()=>{const m=model();m.analyze('H');m.save(false);assert.equal(m.s.sink,'H');});
test('external report survives local mutation',()=>{const m=model();m.analyze('H');m.external();m.save(true);assert.equal(m.s.external.id,'H');assert.equal(m.s.report,null);});
test('local fallback restores export for new report',()=>{const m=model();m.analyze('H');m.save(true);m.analyze('L','local-only');assert.equal(m.s.sink,'L');assert.equal(m.s.exports,true);});
test('new fallback does not alter exported hybrid',()=>{const m=model();m.analyze('H');m.external();m.save(true);m.analyze('L','local-only');assert.equal(m.s.external.id,'H');});
test('valid import invalidates',()=>{const m=model();m.analyze('H');m.importGrid(true);assert.equal(m.s.sink,null);});
test('invalid import retains report',()=>{const m=model();m.analyze('H');m.importGrid(false);assert.equal(m.s.sink,'H');});
test('persistence failure leaves report invalidated',()=>{const m=model();m.analyze('H');m.save(true,false);assert.equal(m.s.storage,'G0');assert.equal(m.s.report,null);});
test('valid recovery does not recover report',()=>{const m=model();m.analyze('H');m.bootstrap(true);assert.equal(m.s.report,null);});
test('invalid recovery starts default without report',()=>{const m=model();m.analyze('H');m.bootstrap(false);assert.equal(m.s.grid,'DEFAULT');assert.equal(m.s.exports,false);});
test('invalidation is idempotent',()=>{const m=model();m.analyze('H');m.invalidate();m.invalidate();assert.equal(m.s.exports,false);});
test('both revisions guard export actions',()=>{for(const s of [src,base])assert.match(s,/if \(!analysisReport\) return;/);});
test('source save/import mutation paths call invalidation',()=>{for(const s of [src,base]){assert.match(section(s,'async function saveCell','async function exportGrid'),/if \(changed\) \{\s*invalidateAnalysis\(\)/);assert.match(section(s,'async function importGrid','\$("#create-form"'),/render\(\);\s*invalidateAnalysis\(\)/);}});
console.log('RESULT',n,'host-only deterministic assertions passed');
