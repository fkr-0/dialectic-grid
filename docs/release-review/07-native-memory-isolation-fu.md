# DG07 native process-isolated memory sampling

OCP: `DIALECTIC-GRID-DG07-NATIVE-MEMORY-ISOLATION-20261121-A-20261121-2B9DE0`
Follow-up: `DG07-NATIVE-MEMORY-ISOLATION-20261121-A`
Parent: `DIALECTIC-GRID-07-RESOURCE-NATIVE-RESPONSE-FU-20261121-A-20261121-2B21F1`
Pinned HEAD: `25b4265de3afcd0847f22a4fe389b73e6662857a`.

## Reproduction and boundary

Host-only; injected fetch implementation, no live providers. No production or shared-file edits.
Read the parent documentation and Node test first. Ran exactly:

    node tests/07-native-memory-isolation-fu.mjs

Node v26.13.1; parent process exit **0**, four child exits **0**, child signals null.
Each case uses a distinct Node process launched with `--expose-gc`, a native `Response`
backed by `ReadableStream`, and 32 empty chunks before one 1 MiB or 16 MiB
UTF-8 payload and close. All four consume exactly 34 source pulls, 0 cancels,
and produce expected parsed success (HTTP 200) or diagnostic error (HTTP 503).
Each child emits one machine-readable JSON record; parent validates and prints
all results. A child timeout of 30 seconds and captured-output limit of 1 MiB
bound the harness. Five-millisecond timer sampling is requested, with explicit
synchronous snapshots at baseline, encoded payload, after read and after GC.
In this run four snapshots were obtained per case: the event loop did not run
the interval callback during the synchronous parts and Promise microtasks.

## Observations

All values below are **MiB** (bytes / 1,048,576), rounded to 2 decimals.
"Max" is the maximum among observed snapshots, not an exact process peak.
Baseline is after one explicit GC, before fixture allocation. AfterGC is after
one further explicit GC and release of local references; the provider closure
and native runtime can still retain references. Full exact-byte output is
emitted by the test.

| Native Response | baseline RSS | max observed RSS | afterGC RSS | max observed external | max observed heapUsed | max observed V8 used heap | child exit |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 200 / 1 MiB | 51.11 | 66.81 | 63.45 | 7.26 | 9.09 | 9.09 | 0 |
| 503 / 1 MiB | 51.29 | 66.84 | 63.29 | 7.26 | 9.10 | 9.10 | 0 |
| 200 / 16 MiB | 51.07 | 126.10 | 62.97 | 52.26 | 24.24 | 24.25 | 0 |
| 503 / 16 MiB | 50.73 | 125.62 | 74.47 | 52.26 | 24.23 | 24.23 | 0 |

The harness also emits baseline, maximum, afterRead and afterGC for
`arrayBuffers`, `heapTotal`, V8 total heap and V8 heap limit.
Maxima are per-field and need not represent the same instant.
The observed 16 MiB success and error cases both fully consume their bodies.
The HTTP 503 diagnostic excerpt is short but does not bound body consumption.

## Comparison with parent oracle

`node --expose-gc tests/07-resource-native-response-fu.mjs` exited **0**
in this run. Its fake response cases and four native cases execute in one
process. Baselines for later cases therefore include prior fixture effects
and allocator reuse (e.g., its 16 MiB success baseline RSS was 100,093,952
bytes vs isolated 53,555,200 bytes). The new test gives independent
per-fixture absolute baselines and measured maxima. The two test designs
cannot support direct causal comparison of delta RSS or infer exact allocation
overhead: fixture construction, JIT, GC, garbage lifetime, allocator behavior,
sampling order and process startup differ.

## Limits and safety

- These are process-level observations of native `Response` decoding under
  one Node version, not application heap-only cost or exact peak resident bytes.
- Timers are not preemptive. Transient allocations between samples can be
  missed; the observed maxima are **lower bounds** on actual maxima.
- Bytes counted are bytes enqueued from an in-memory JS fixture. They are
  neither network wire bytes nor proof about compression, chunked transfer,
  Content-Length, TLS buffering or real providers.
- The single large chunk itself and the string/encoding stage dominate some
  allocations. Real network chunk shape can differ.
- `global.gc()` is advisory; external accounting and RSS are allocator/runtime
  metrics, not proof of reachable objects or leaks.
- No production byte cap, cancellation fix, or resource policy is tested.
  This oracle supports the parent's finding of unbounded full-body consumption
  for these fixtures, not a universal worst-case memory bound.

## Independent follow-up proposals (non-overlapping)

1. **Sampling schedule falsification**: Own unique `tests/07-native-memory-sampling-fu.mjs`
   and `docs/release-review/07-native-memory-sampling-fu.md`. Test 1 MiB/16 MiB
   chunked async vs one-chunk streams with controlled macrotask yielding; count
   timer samples, quantify sampled maxima and missed intervals. Host-only,
   baseline pinned, no production edits/live providers. Verify exact command,
   exits, hashes. Identity `DG07-NATIVE-MEMORY-SAMPLING-20261121-B`.
2. **Retention after GC repeatability**: Own unique
   `tests/07-native-memory-retention-fu.mjs` and
   `docs/release-review/07-native-memory-retention-fu.md`. Run independent
   process replicates with bounded explicit GC cycles and drop all reachable
   fixture closures; report distributions and retained RSS/external with no
   leak claims. No production edits/live providers. Exact command, exits, hashes.
   Identity `DG07-NATIVE-MEMORY-RETENTION-20261121-C`.
3. **Response body cancel comparison**: Own unique
   `tests/07-native-memory-cancel-fu.mjs` and
   `docs/release-review/07-native-memory-cancel-fu.md`. Compare a bounded
   reader with native `Response.text()/json()` on 503/200 for async 16 MiB
   source, record read/cancel counts and process-isolated memory. No source
   edits, no live providers. Exact command, exits, hashes and honest limits.
   Identity `DG07-NATIVE-MEMORY-CANCEL-20261121-D`.

Operator dispatch subject to fleet capacity and ownership checks; proposals
are not evidence that workers were launched. Every child must read the
chatgpt-operator and chatgpt-fleet skills, use canonical `chatgpt-ops`
and carry the mandatory recursive delegation and campaign contract verbatim.
