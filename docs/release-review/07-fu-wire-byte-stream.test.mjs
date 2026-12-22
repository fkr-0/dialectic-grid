import assert from "node:assert/strict";
import { createOpenAICompatibleProvider } from "../../web/analysis.mjs";
const snapshot = {title:"fixture",rows:1,columns:1,revision:0,cells:[{thesis:"a",antithesis:"b",synthesis:""}]};
const payload = (summary = "ok") => JSON.stringify({choices:[{message:{content:JSON.stringify({summary})}}]});
const encoder = new TextEncoder();
const target = 262144;
const fit = (prefix, bytes) => prefix + " ".repeat(bytes - encoder.encode(prefix).length);
const cases = [
  ["exact-262144",fit(payload(),target),[131072,131072],null],
  ["over-262145",fit(payload(),target+1),[131072,131073],null],
  ["astral-over-utf8",fit(payload("😀".repeat(65500)),target+1),[1,2,3,4096],null],
  ["declared-long-actual-short",payload(),[5,7,13],String(target+100)],
  ["declared-short-actual-long",fit(payload(),target+1),[17,3,4096],String(5)],
];
for (const [name,raw,sizes,declared] of cases) {
  let offset=0, chunks=0, readBytes=0, textCalls=0, fetchCalls=0;
  const bytes=encoder.encode(raw);
  const stream=new ReadableStream({pull(c) {
    if(offset>=bytes.length) {c.close();return;}
    const n=sizes[chunks%sizes.length];const end=Math.min(offset+n,bytes.length);
    c.enqueue(bytes.slice(offset,end));readBytes+=end-offset;offset=end;chunks++;
  }});
  const response=new Response(stream,{headers:declared===null?{}:{"content-length":declared}});
  const originalText=response.text.bind(response);
  response.text=()=>{textCalls++;return originalText();};
  const provider=createOpenAICompatibleProvider({endpoint:"https://example.invalid/v1",model:"fixture",fetchImpl:async()=>{fetchCalls++;return response;}});
  let outcome="accepted";
  try {await provider.analyze({snapshot,localReport:{cells:[],summary:'fixture',totals:{}}});} catch(e) {outcome="rejected:"+e.message;}
  assert.equal(fetchCalls,1);assert.equal(textCalls,1);assert.equal(readBytes,bytes.length);
  console.log(JSON.stringify({name,wireBytes:bytes.length,jsUnits:raw.length,declared,fetchCalls,textCalls,chunks,readBytes,outcome}));
}
