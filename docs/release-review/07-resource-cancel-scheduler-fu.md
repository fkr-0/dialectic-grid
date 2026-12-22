# DG07 resource cancellation scheduler follow-up

- OCP: DIALECTIC-GRID-07-RESOURCE-CANCEL-SCHEDULER-FU-20261121-B-20261121-452924
- Parent: DIALECTIC-GRID-11-20261121-C92281
- Pinned HEAD: 25b4265de3afcd0847f22a4fe389b73e6662857a
- Scope: host-only, synthetic transport, no production edits or live provider.

## Reproduction

`node tests/07-utf8-resource-oracle.mjs` exits 0 (13 cases); all synthetic success responses use json=1, bodyGets=reads=cancels=0. Error path uses text=1.

`node tests/07-resource-cancel-scheduler-fu.mjs` exits 0 (Node v26.13.1). Observed baseline: reads=0, cancels=0, bodyGets=0, jsons=1.

| Reference schedule | Outcome | Reads | Cancels | Peak outstanding | Outstanding after test | Listener add/remove |
|---|---|---:|---:|---:|---:|---|
| 10,000 empty chunks | empty cap | 1025 | 1 | 0 | 0 | 1/1 |
| hung read, abort | aborted | 1 | 1 | 1 | 1 | 1/1 |
| empty chunks, hung cancel | empty cap | 1025 | 1 | 1 | 1 | 1/1 |
| empty chunks, rejected cancel | empty cap | 1025 | 1 | 0 | 0 | 1/1 |
| abort before reader acquisition | pre-aborted | 0 | 0 | 0 | 0 | 1/1 |
| late read settlement after abort | aborted | 1 | 1 | 1 | 0 | 1/1 |

The test prints a machine-readable JSON object containing every counter, outcome and Node version. Every case has a 200 ms watchdog; the output here reflects the observed successful run (no WATCHDOG). Every reference failure invokes cancel at most once; cancellation is best effort, not awaited, and rejection is explicitly handled. Listener accounting measures the reference's add/remove calls, not native EventTarget internals.

## Finding and limitations

At `web/analysis.mjs:621-627`, the live provider path awaits `response.text()` on HTTP failure or `response.json()` on success. The `response.body` getter is untouched. Thus fake stream schedules cannot substantiate any baseline byte, empty-read, cancel, or retained-memory limit. Its fetch timeout is an AbortController signal; response consumers that ignore it can remain pending. The reference exercises an intentionally new algorithm, not an existing candidate implementation.

Outstanding counts are logical unresolved fake promises, **not** heap bytes. The read-hang and cancel-hang cases deliberately leave one pending promise alive at completion; late settlement reduces the count to zero. No native fetch, decompression, backpressure, GC reachability, or browser timing is established. The deterministic abort uses microtasks and does not prove real scheduling fairness.

## Repair constraints

1. Bound empty chunks independently from a 262144-byte inclusive cap, including asynchronous fairness yield or a wall-clock/read budget for hostile microtask streams.
2. Race every potentially hung read against cancellation/deadline; handle pre-aborted signals before acquiring a reader.
3. Invoke cancel at most once, never make completion depend on its settlement, and attach rejection handling immediately; document whether cancel failure matters to diagnostics.
4. Remove abort listeners on all exits; ensure an outstanding promise cannot cause unhandled rejection on later settlement.
5. Distinguish buffered JS chunks from raw wire bytes and avoid relying on Content-Length or post-hoc diagnostic truncation.
6. Preserve JSON-only adapter compatibility until stream support is explicitly negotiated.

## Exact observed stdout and exit

Command: `node tests/07-resource-cancel-scheduler-fu.mjs`

Exit code: 0

```json
{
  "node": "v26.13.1",
  "baseline": {
    "reads": 0,
    "cancels": 0,
    "outstanding": 0,
    "peakOutstanding": 0,
    "adds": 0,
    "removes": 0,
    "bodyGets": 0,
    "jsons": 1
  },
  "reference": [
    {
      "mode": "empty-10k",
      "result": "empty cap",
      "reads": 1025,
      "cancels": 1,
      "outstanding": 0,
      "peakOutstanding": 0,
      "adds": 1,
      "removes": 1,
      "bodyGets": 1,
      "jsons": 0,
      "listenerBalance": 0
    },
    {
      "mode": "read-hangs",
      "result": "aborted",
      "reads": 1,
      "cancels": 1,
      "outstanding": 1,
      "peakOutstanding": 1,
      "adds": 1,
      "removes": 1,
      "bodyGets": 1,
      "jsons": 0,
      "listenerBalance": 0
    },
    {
      "mode": "cancel-hangs",
      "result": "empty cap",
      "reads": 1025,
      "cancels": 1,
      "outstanding": 1,
      "peakOutstanding": 1,
      "adds": 1,
      "removes": 1,
      "bodyGets": 1,
      "jsons": 0,
      "listenerBalance": 0
    },
    {
      "mode": "cancel-rejects",
      "result": "empty cap",
      "reads": 1025,
      "cancels": 1,
      "outstanding": 0,
      "peakOutstanding": 0,
      "adds": 1,
      "removes": 1,
      "bodyGets": 1,
      "jsons": 0,
      "listenerBalance": 0
    },
    {
      "mode": "pre-abort",
      "result": "pre-aborted",
      "reads": 0,
      "cancels": 0,
      "outstanding": 0,
      "peakOutstanding": 0,
      "adds": 1,
      "removes": 1,
      "bodyGets": 0,
      "jsons": 0,
      "listenerBalance": 0
    },
    {
      "mode": "late-read",
      "result": "aborted",
      "reads": 1,
      "cancels": 1,
      "outstanding": 0,
      "peakOutstanding": 1,
      "adds": 1,
      "removes": 1,
      "bodyGets": 1,
      "jsons": 0,
      "listenerBalance": 0
    }
  ]
}
```

Fleet observation before follow-up dispatch: `chatgpt-ops status` reported `operator.admission.allowed=false`, reason `generation target reached`, 32 working tasks. Three exact prompt files were saved; no dispatch attempted under this capacity state.
