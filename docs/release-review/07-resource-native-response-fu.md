# DG07 native Response read-back / memory oracle

OCP: DIALECTIC-GRID-07-RESOURCE-NATIVE-RESPONSE-FU-20261121-A-20261121-2B21F1
Parent: DIALECTIC-GRID-11-20261121-C92281
Pinned HEAD: 25b4265de3afcd0847f22a4fe389b73e6662857a

## Scope and reproduction

Host-only, injected `fetchImpl`; no production source modifications, no live providers.
Read `docs/release-review/07-utf8-resource-oracle.md` and ran `node tests/07-utf8-resource-oracle.mjs` first (exit 0, 13 cases).
Then ran:

    node --expose-gc tests/07-resource-native-response-fu.mjs

Observed Node v26.13.1; exit 0. Both fake cases validate `json()` on HTTP 200 and `text()` on 503. Native ReadableStream Response cases used 1,048,576 and 16,777,216 encoded bytes, each preceded by 32 zero-length chunks. Each native case observed exactly 34 `pull()` calls (32 empties, one data chunk, one close) and 0 `cancel()` calls. All HTTP 200 responses returned `{ok:true}`; all HTTP 503 cases threw `AI endpoint failed with HTTP 503: unavailable`. HTTP 503 consumed the full body although its error excerpt is 240 characters.

## Memory observations

All figures are bytes and snapshots from `process.memoryUsage()` around tests, with `global.gc()` requested when available.

| case | delta RSS | delta heapUsed | delta external | delta arrayBuffers |
| --- | ---: | ---: | ---: | ---: |
| native 200 1 MiB | 14,512,128 | 4,202,560 | 4,394,972 | 1,057,668 |
| native 503 1 MiB | 1,966,080 | 75,072 | 1,048,576 | 1,048,576 |
| native 200 16 MiB | 33,423,360 | 78,984 | 32,505,856 | 16,777,216 |
| native 503 16 MiB | 18,763,776 | 71,544 | 33,554,432 | 16,777,216 |

Absolute baseline/after-read/after-GC measurements are emitted in test stdout. This is not a heap peak profiler: JIT, response construction, prior cases, stream queueing, allocator reuse, timing and GC nondeterminism affect results. `global.gc()` is advisory; references to the fixture and its encoded bytes remain in scope. RSS and external accounting differ from live object reachability. Allocation already occurs in `TextEncoder.encode` before the Response is consumed. Counts are stream-source pulls and JS bytes enqueued, **not** network read calls, decompressed transfer overhead or actual wire bytes. The fake object cannot measure native buffering.

## Finding and repair constraints

The pinned provider invokes native `response.json()` for success, native `response.text()` for error, and excerpts the diagnostic *after* full read. The tested 16 MiB fixtures were consumed with no application byte budget. On success, parsing an oversized JSON body (valid envelope plus padding) also has no pre-parse application ceiling.

A repair should enforce an inclusive decoded-byte limit on actual ReadableStream chunks, including bounded error diagnostics; reject oversize chunks before accumulation; handle empty-chunk exhaustion, malformed chunks, read/abort/cancel races and HTTP headers as advisory. Its cancellation must be bounded and listeners detached. This oracle **does not** validate the proposed repair, network transport decompression, Content-Length policy, delayed/infinite producer hangs, peak transient memory or provider compliance. No production-source edit was made.

Test artifact: `tests/07-resource-native-response-fu.mjs`.

## Observed stdout, verification rerun (exit 0)

~~~json
{
  "node": "v26.13.1",
  "gcExposed": true,
  "units": "memory and deltas in bytes; allocated/queued decoded JS bytes, not network wire bytes",
  "results": [
    {
      "name": "fake 200",
      "status": 200,
      "jsons": 1,
      "texts": 0,
      "error": null,
      "memory": null
    },
    {
      "name": "fake 503",
      "status": 503,
      "jsons": 0,
      "texts": 1,
      "error": "AI endpoint failed with HTTP 503: unavailable",
      "memory": null
    },
    {
      "name": "native 200 1MiB",
      "status": 200,
      "bytesEnqueuedNotWireBytes": 1048576,
      "emptyPulls": 32,
      "pulls": 34,
      "cancels": 0,
      "error": null,
      "memory": {
        "baseline": {
          "rss": 52592640,
          "heapUsed": 5572992,
          "external": 3125192,
          "arrayBuffers": 1186479
        },
        "afterRead": {
          "rss": 67538944,
          "heapUsed": 9775552,
          "external": 7520164,
          "arrayBuffers": 2244147
        },
        "afterGC": {
          "rss": 66457600,
          "heapUsed": 8516752,
          "external": 6471588,
          "arrayBuffers": 1195571
        }
      },
      "deltas": {
        "rss": 14946304,
        "heapUsed": 4202560,
        "external": 4394972,
        "arrayBuffers": 1057668
      }
    },
    {
      "name": "native 503 1MiB",
      "status": 503,
      "bytesEnqueuedNotWireBytes": 1048576,
      "emptyPulls": 32,
      "pulls": 34,
      "cancels": 0,
      "error": "AI endpoint failed with HTTP 503: unavailable",
      "memory": {
        "baseline": {
          "rss": 66502656,
          "heapUsed": 8505280,
          "external": 6471588,
          "arrayBuffers": 1195571
        },
        "afterRead": {
          "rss": 68468736,
          "heapUsed": 8580352,
          "external": 7520164,
          "arrayBuffers": 2244147
        },
        "afterGC": {
          "rss": 68632576,
          "heapUsed": 8521648,
          "external": 6471588,
          "arrayBuffers": 1195571
        }
      },
      "deltas": {
        "rss": 1966080,
        "heapUsed": 75072,
        "external": 1048576,
        "arrayBuffers": 1048576
      }
    },
    {
      "name": "native 200 16MiB",
      "status": 200,
      "bytesEnqueuedNotWireBytes": 16777216,
      "emptyPulls": 32,
      "pulls": 34,
      "cancels": 0,
      "error": null,
      "memory": {
        "baseline": {
          "rss": 101138432,
          "heapUsed": 24242632,
          "external": 22200228,
          "arrayBuffers": 16924211
        },
        "afterRead": {
          "rss": 134561792,
          "heapUsed": 24321616,
          "external": 54706084,
          "arrayBuffers": 33701427
        },
        "afterGC": {
          "rss": 101310464,
          "heapUsed": 24258312,
          "external": 21151652,
          "arrayBuffers": 16924211
        }
      },
      "deltas": {
        "rss": 33423360,
        "heapUsed": 78984,
        "external": 32505856,
        "arrayBuffers": 16777216
      }
    },
    {
      "name": "native 503 16MiB",
      "status": 503,
      "bytesEnqueuedNotWireBytes": 16777216,
      "emptyPulls": 32,
      "pulls": 34,
      "cancels": 0,
      "error": "AI endpoint failed with HTTP 503: unavailable",
      "memory": {
        "baseline": {
          "rss": 115978240,
          "heapUsed": 24258088,
          "external": 37928868,
          "arrayBuffers": 16924211
        },
        "afterRead": {
          "rss": 134766592,
          "heapUsed": 24329632,
          "external": 54706084,
          "arrayBuffers": 33701427
        },
        "afterGC": {
          "rss": 128135168,
          "heapUsed": 24274072,
          "external": 37928868,
          "arrayBuffers": 16924211
        }
      },
      "deltas": {
        "rss": 18788352,
        "heapUsed": 71544,
        "external": 16777216,
        "arrayBuffers": 16777216
      }
    }
  ]
}
~~~
