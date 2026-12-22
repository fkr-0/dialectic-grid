import assert from 'node:assert/strict';
import {test} from 'node:test';
import {createHash} from 'node:crypto';
import {execFileSync} from 'node:child_process';
import vm from 'node:vm';
const SHAS=['25b4265de3afcd0847f22a4fe389b73e6662857a','7f07e440acdb1cd5dc9b975ec1f69b23424e27e5'];
const cell=thesis=>({thesis,antithesis:'',synthesis:''});
function deferred(){let resolve,reject;const promise=new Promise((a,b)=>{resolve=a;reject=b});return {promise,resolve,reject}}
async function fresh(sha){
 const source=execFileSync('git',['show',sha+':web/core.mjs'],{encoding:'utf8'});
 const pending=[];const digest=(algorithm,bytes)=>{const gate=deferred();pending.push({gate,bytes:Buffer.from(bytes)});return gate.promise};
 const context=vm.createContext({TextEncoder,Uint8Array,crypto:{subtle:{digest}}});
 const mod=new vm.SourceTextModule(source,{context});await mod.link(()=>{throw Error('imports unexpected')});await mod.evaluate();
 const creating=mod.namespace.GridWorkspace.create({rows:1,columns:1,timestamp:'2026-01-01T00:00:00Z'});
 const settle=async i=>{assert.ok(pending[i]);pending[i].gate.resolve(createHash('sha256').update(pending[i].bytes).digest());await new Promise(r=>setImmediate(r))};
 await settle(0);return {grid:await creating,pending,settle};
}
for(const sha of SHAS)test(sha.slice(0,8),async t=>{
 await t.test('pending edit hides state and audit',async()=>{const h=await fresh(sha),p=h.grid.editCell(0,cell('A'));assert.equal(h.grid.snapshot().revision,0);assert.equal(h.grid.provenance().length,1);await h.settle(1);assert.equal(await p,true);assert.equal(h.grid.snapshot().revision,1)});
 await t.test('pending resize hides geometry',async()=>{const h=await fresh(sha),p=h.grid.resize(1,2);assert.equal(h.grid.snapshot().columns,1);await h.settle(1);await p;assert.equal(h.grid.snapshot().columns,2)});
 await t.test('parallel edits duplicate base revision',async()=>{const h=await fresh(sha),a=h.grid.editCell(0,cell('A')),b=h.grid.editCell(0,cell('B'));await h.settle(1);await a;await h.settle(2);await b;assert.equal(h.grid.snapshot().revision,1);assert.equal(h.grid.provenance().length,3);assert.equal(h.grid.provenance()[2].change.baseRevision,0)});
 await t.test('reverse digest order overwrites newer edit',async()=>{const h=await fresh(sha),a=h.grid.editCell(0,cell('A')),b=h.grid.editCell(0,cell('B'));await h.settle(2);await b;await h.settle(1);await a;assert.equal(h.grid.snapshot().cells[0].thesis,'A')});
 await t.test('edit then resize drops cell mutation',async()=>{const h=await fresh(sha),a=h.grid.editCell(0,cell('A')),b=h.grid.resize(1,2);await h.settle(1);await a;await h.settle(2);await b;assert.equal(h.grid.snapshot().cells[0].thesis,'');assert.equal(h.grid.snapshot().revision,1)});
 await t.test('resize then edit retains geometry but duplicate revision',async()=>{const h=await fresh(sha),a=h.grid.resize(1,2),b=h.grid.editCell(0,cell('B'));await h.settle(1);await a;await h.settle(2);await b;assert.equal(h.grid.snapshot().columns,2);assert.equal(h.grid.snapshot().revision,1)});
 await t.test('no-op edit avoids digest',async()=>{const h=await fresh(sha);assert.equal(await h.grid.editCell(0,cell('')),false);assert.equal(h.pending.length,1)});
 await t.test('no-op resize avoids digest',async()=>{const h=await fresh(sha);assert.equal(await h.grid.resize(1,1),false);assert.equal(h.pending.length,1)});
 await t.test('rejected digest avoids state mutation',async()=>{const h=await fresh(sha),p=h.grid.editCell(0,cell('A'));h.pending[1].gate.reject(Error('digest failure'));await assert.rejects(p,/digest failure/);assert.equal(h.grid.snapshot().revision,0);assert.equal(h.grid.provenance().length,1)});
});