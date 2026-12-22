# Provider response streaming budget — independent verification

OCP: DIALECTIC-GRID-07-FOLLOWUP-STREAM-BUDGET-20261120-45981D
Source: agent/dg-040-web-analysis at 7f07e44; host-only fake fetch, no real API.

## Reproduced failures

- Unicode: `response.text()` returning a valid chat completion containing `"😀".repeat(70000)` resolves despite exceeding 256 KiB as UTF-8. The code compares JavaScript UTF-16 `raw.length` instead of encoded bytes.
- Content-Length mismatch: `headers.get() => "9999999"` plus a short valid body resolves: header unexamined.
- Streaming: a fake `body` stream with 400000 bytes, accompanied by short `text()` result, resolves: the stream is never read and bounded.
- Uncooperative transport: `fetchImpl: () => new Promise(() => {})` remains pending beyond 65 ms with `timeoutMs:20`; controller abort does not force settlement.

## Source evidence

- `web/analysis.mjs:8`: 256*1024 cap.
- `:584-587`, `:640`: UTF-16 length checks, not UTF-8 byte checks.
- `:619-623`: unbounded error-body `text()` before excerpt.
- `:633-641`: unbounded success-body `text()` before limit; `json()`-only mock serializes before limit.
- `:596-600`: abort timer, but no deadline race.

## Reproduce

Using `createOpenAICompatibleProvider({endpoint:"https://example.invalid/v1",model:"fake",fetchImpl,timeoutMs:20})`, call `analyze({snapshot,localReport})` where snapshot is `{title:"T",rows:1,columns:1,revision:0,cells:[{thesis:"a",antithesis:"b",synthesis:"c"}]}` and localReport is `{summary:"x",totals:{},cells:[]}`. Construct `payload(s) = JSON.stringify({choices:[{message:{content:JSON.stringify({summary:s})}}]})`. Use fake responses respectively `{ok:true,text:async()=>payload("😀".repeat(70000))}`, `{ok:true,headers:{get:()=>"9999999"},text:async()=>payload("ok")}`, `{ok:true,body:new ReadableStream({start(c){c.enqueue(new Uint8Array(400000));c.close()}}),text:async()=>payload("ok")}`, and a never-resolving fetch. Race last against a 65 ms watchdog.

## Narrow corrective patch proposal (not applied)

1. Add `readBoundedResponse`: inspect numeric Content-Length as early rejection only; stream via `response.body.getReader()`, count `Uint8Array.byteLength` before retaining chunks, cancel on overflow, decode UTF-8 with fatal TextDecoder. Enforce 262144 actual bytes independent of declared length.
2. For `text()`-only test doubles, check `TextEncoder.encode(text).byteLength` after reading (document that this cannot cap allocations); for `json()`-only doubles, check serialized UTF-8 bytes and document their non-streaming limitation.
3. Share reader for success and HTTP error paths; retain only a 240-character sanitized error excerpt. Validate envelope and content shape; preserve local fallback.
4. Race the entire fetch/read phase against an explicit wall-clock deadline, abort on expiry, settle even when injected transport ignores signal, and attach rejection handlers to abandoned work. Clear timers/readers on completion.
5. Preserve existing item/text sanitation separately from wire-byte limits.

## Required regression matrix

262144/262145 wire bytes; tiny/huge and huge/tiny Content-Length mismatch; chunk boundaries splitting UTF-8 astral sequences; malformed UTF-8; never-settling fetch and `reader.read()`; huge HTTP error body; json-only mocks; nested unexpected envelopes; `analyzeGrid` local fallback. No real endpoint.
