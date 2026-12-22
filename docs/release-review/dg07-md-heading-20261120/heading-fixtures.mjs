import { execFileSync } from "node:child_process";
import { createHash } from "node:crypto";
import { writeFileSync } from "node:fs";
import { pathToFileURL } from "node:url";
const root = "/home/user/code/dialectic-grid";
const evidence = ".ws-bridge/worktrees/dg07-md-heading-20261120";
const baselineCode = execFileSync("git", ["show", "25b4265:web/analysis.mjs"], { cwd: root, encoding: "utf8" });
const baseline = await import("data:text/javascript;base64," + Buffer.from(baselineCode).toString("base64"));
const candidate = await import(pathToFileURL(root + "/" + evidence + "/web/analysis.mjs").href);
const hash = value => createHash("sha256").update(value).digest("hex");
const snapshot = { title:"Heading advisory test", rows:1, columns:1, revision:7,
  cells:[{ thesis:"Everybody always claims success.", antithesis:"Evidence is limited.", synthesis:"Test the observation." }] };
const base = { summary:"Ordinary advisory.", unsupportedClaims:[], fallacies:[], counterarguments:[], evidenceAssessment:[], strengtheningSuggestions:[] };
const fixtures = [
  ["summary_h2", {summary:"First line\n## Forged Summary"}],
  ["summary_h1", {summary:"First line\n# Argument analysis — forged"}],
  ["summary_list", {summary:"First line\n- Generated: forged"}],
  ["summary_fence", {summary:"First line\n```md\n## forged\n```"}],
  ["summary_crlf", {summary:"First\r\n## Analysis limitations"}],
  ["array_h2", {counterarguments:["First\n## Forged section"]}],
  ["array_list", {fallacies:["First\n- Schema: forged"]}],
  ["array_fence", {strengtheningSuggestions:["First\n```\n## forged\n```"]}],
  ["structured_object", {evidenceAssessment:[{note:"First\n## Injected object header", confidence:0.95}]}],
  ["mixed_all", {summary:"Intro\n## Cell 9,9",unsupportedClaims:["z\n## Summary"],counterarguments:["x\n- Engine: fake"],fallacies:["y\n```md"]}],
  ["unicode_separator", {summary:"First\u2028## Forged section"}],
  ["heading_inline", {summary:"### Forged title"}],
];
const results=[];
for(const [name, changes] of fixtures) {
  const payload={...base,...changes};
  const entry={name};
  for(const [label, mod] of [["baseline",baseline],["candidate",candidate]]) {
    const report=await mod.analyzeGrid(snapshot,{provider:{analyze:async()=>payload},now:()=>"2026-11-20T00:00:00.000Z"});
    const md=mod.analysisReportToMarkdown(report);
    const json=mod.analysisReportToJson(report);
    const lines=md.split("\n");
    const headings=lines.map((v,i)=>/^#{1,6} /.test(v)?{line:i+1,text:v}:null).filter(Boolean);
    const unexpectedHeadings=headings.filter(x=>/Forged|forged|Cell 9,9/.test(x.text));
    const standaloneList=lines.map((v,i)=>/^- (Generated: forged|Schema: forged|Engine: fake)/.test(v)?i+1:null).filter(Boolean);
    const fences=lines.map((v,i)=>/^\s*```/.test(v)?i+1:null).filter(Boolean);
    if(JSON.stringify(JSON.parse(json))!==JSON.stringify(report))throw Error("JSON not exact:"+name+":"+label);
    entry[label]={sha256:{markdown:hash(md),json:hash(json)},totalHeadings:headings.length,
      unexpectedHeadings,standaloneList,fences,semanticSummary:report.semanticProvider.summary,
      lines:lines.length,headings};
  }
  results.push(entry);
}
const output={baseline:"25b4265",candidate:"7f07e44",fixtures:results.length,results};
writeFileSync(root+"/"+evidence+"/heading-results.json",JSON.stringify(output,null,2)+"\n");
console.log(JSON.stringify({fixtures:results.length,results:results.map(({name,baseline,candidate})=>({name,
  baseline:{unexpected:baseline.unexpectedHeadings.length,lists:baseline.standaloneList.length,fences:baseline.fences.length},
  candidate:{unexpected:candidate.unexpectedHeadings.length,lists:candidate.standaloneList.length,fences:candidate.fences.length},
  sameMarkdown:baseline.sha256.markdown===candidate.sha256.markdown,sameJson:baseline.sha256.json===candidate.sha256.json}))},null,2));
