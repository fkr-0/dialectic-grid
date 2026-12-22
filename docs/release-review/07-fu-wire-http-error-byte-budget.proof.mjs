const modulePath = process.env.DG_ANALYSIS_MODULE ?? "/home/user/.ws-bridge/worktrees/dialectic-grid-web-analysis/web/analysis.mjs";
const { createOpenAICompatibleProvider } = await import(modulePath);
const LIMIT=256*1024;
const args={snapshot:{title:"Fake",rows:1,columns:1,cells:[]},localReport:{summary:"fake",totals:{},cells:[]}};
const sizes=[LIMIT-1,LIMIT,LIMIT+1];
for (const status of [400,503]) {
 for (const n of sizes) {
  for (const claimed of [undefined,"1",String(n+4096)]) {
   let reads=0,bytes=0,cancels=0,textCalls=0;
   const body=new ReadableStream({pull(c){reads++;const count=Math.min(8192,n-bytes);if(count===0){c.close();return;}bytes+=count;c.enqueue(new Uint8Array(count).fill(65));},cancel(){cancels++;}});
   const fetchImpl=async()=>({ok:false,status,headers:new Headers(claimed===undefined?{}:{"content-length":claimed}),body,async text(){textCalls++;return await new Response(body).text();}});
   const provider=createOpenAICompatibleProvider({endpoint:"http://localhost:9999",model:"fake",fetchImpl});
   let message;try{await provider.analyze(args);}catch(e){message=e.message;}
   console.log(JSON.stringify({status,n,claimed:claimed??"absent",reads,bytes,cancels,textCalls,message:message?.slice(0,45)}));
  }
 }
}
for (const chunks of [[131072,131072],[131072,131073],[1,1,262143]]) {
 let reads=0,bytes=0,cancels=0;
 const body=new ReadableStream({pull(c){if(reads===chunks.length){c.close();return;}const n=chunks[reads++];bytes+=n;c.enqueue(new Uint8Array(n).fill(65));},cancel(){cancels++;}});
 const provider=createOpenAICompatibleProvider({endpoint:"http://localhost:9999",model:"fake",fetchImpl:async()=>({ok:false,status:500,body,async text(){return new Response(body).text();}})});
 try{await provider.analyze(args);}catch{}
 console.log(JSON.stringify({chunks,reads,bytes,cancels}));
}
