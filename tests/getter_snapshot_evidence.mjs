import assert from 'node:assert/strict';
import { createOpenAICompatibleProvider } from '../web/analysis.mjs';
const payload=JSON.stringify({choices:[{message:{content:'{}'}}]});
const cases=[
 ['plain text', {text(){this.tc++;return payload;}},'ok',0,0,1,0],
 ['text getter stable', {get text(){this.tg++;return function(){this.tc++;return payload}}},'ok',2,0,1,0],
 ['text getter function then undefined', {get text(){this.tg++;return this.tg===1?function(){this.tc++;return payload}:undefined}},'error',2,0,0,0],
 ['text getter changed identity', {get text(){this.tg++;return this.tg===1?function(){this.tc++;return 'broken'}:function(){this.tc++;return payload}}},'ok',2,0,1,0],
 ['json plain fallback', {json(){this.jc++;return {choices:[{message:{content:'{}'}}]}}},'ok',0,0,0,1],
 ['json getter stable', {get json(){this.jg++;return function(){this.jc++;return {choices:[{message:{content:'{}'}}]}}}},'ok',0,1,0,1],
 ['json getter throws', {get json(){this.jg++;throw Error('json getter thrown')}},'error',0,1,0,0],
 ['both noncallable', {text:42,json:null},'error',0,0,0,0],
 ['text getter throws', {get text(){this.tg++;throw Error('text getter thrown')}},'error',1,0,0,0],
 ['text getter nonfunction json getter throws', {text:0,get json(){this.jg++;throw Error('json getter thrown')}},'error',0,1,0,0],
];
for(const [name, properties, outcome,tg,jg,tc,jc] of cases){
 const response=Object.assign({ok:true,tg:0,jg:0,tc:0,jc:0},Object.getOwnPropertyDescriptors(properties)?{}:{});
 Object.defineProperties(response,Object.getOwnPropertyDescriptors(properties));
 const provider=createOpenAICompatibleProvider({endpoint:'https://example.org',model:'fake',fetchImpl:async()=>response});
 let result='ok',error='';
 try{await provider.analyze({snapshot:{title:'test',rows:1,columns:1,revision:0,cells:[{thesis:'a',antithesis:'b',synthesis:'c'}]},localReport:{summary:'',totals:{},cells:[]}})}catch(e){result='error';error=e.message}
 console.log(name,result,error);
 const actual=[response.tg,response.jg,response.tc,response.jc];
 assert.deepEqual(actual,[tg,jg,tc,jc],name+' counters');
 assert.equal(result,outcome,name+' outcome');
 console.log(JSON.stringify({name,result,error,observed:{textGetter:response.tg,jsonGetter:response.jg,textCalls:response.tc,jsonCalls:response.jc}}));
}
