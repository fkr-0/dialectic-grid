# R8/R9 CSS-to-backing pixel conversion validation — B2

- OCP: `DIALECTIC-GRID-DG-SV-R8R9-PIXEL-VALIDATION-20261120-B2-20261120-1C3424`
- Dispatch attempt: `03d4bde9693d4867be9a431b0d1d97c4`
- Parent: `DIALECTIC-GRID-DG-SV-RESTORE-R8-R9-DPR-20261120-20261120-F8E1E2`
- Baseline: `25b4265de3afcd0847f22a4fe389b73e6662857a`
- Candidate: `c91888f2bbf5e7d4014dd8a95c8484d4a5031c7f`
- Candidate contract SHA-256: `926cbf3c8e1db6dda648f4a266b1bb11010959cf`

## Verdict

**No observed CSS-to-backing conversion exists in the inspected baseline/candidate.** The candidate is a proposed logical scene-view contract plus a Rust fixture oracle, not a browser or canvas adapter. Candidate documentation explicitly says it is not a production Rust export or wire format (`docs/architecture/scene-view-v1-contract.md:1-3`), labels the schema as proposed and not implemented as Rust types (`docs/architecture/scene-view-v1-contract.md:11-13`), and identifies the fixture data as test-only rather than API export (`docs/architecture/scene-view-v1-contract.md:38-40`). The parent review likewise separates proposal from implementation (`docs/reviews/scene-view-r8-r9-dpr-fu.md:8-20,61-67).

The candidate schema has a logical viewport in world coordinates (`docs/architecture/scene-view-v1-contract.md:18-23`), a presentation-only render tick (`docs/architecture/scene-view-v1-contract.md:26-28`), and generic resize/context-loss requirements (`docs/architecture/scene-view-v1-contract.md:42-44`). It does **not** define CSS width/height, DPR, pixel rounding, backing dimensions, browser canvas limits, a CSS/backing transform, or an atomic pixel commit. The candidate contract is thus silent on the entire conversion under review.

The candidate fixture test accepts/rejects logical viewport dimensions and world bounds (`tests/scene_view_contract.rs:119-149`); those are world-coordinate constraints, not device-pixel validation. The inspected baseline renderer is terminal text rendering (`src/render.rs:34-44`), with terminal column/row options (`src/render.rs:11-25`); it does not provide evidence of an HTML canvas path. This is an implementation-inventory result, not proof that no unrelated external adapter exists.

## Explicit normative proposal (not observed implementation)

For a future adapter, define one pure conversion function with inputs:

`(cssW, cssH, dpr)`

and one immutable accepted result:

`(cssW, cssH, dpr, backingW, backingH, scaleX, scaleY)`.

Proposed validation/order:

1. Require `cssW`, `cssH`, and `dpr` to be finite and strictly positive. Zero or negative CSS extents suspend rendering; they must not fall back to a prior valid extent.
2. Compute `rawW = cssW * dpr` and `rawH = cssH * dpr`; reject non-finite products before integer conversion.
3. Use positive-domain nearest integer, ties upward (`Math.round` semantics): `backingW = floor(rawW + 0.5)`, likewise height. Require each rounded dimension to be at least 1. Subpixel extents that round to zero are non-renderable.
4. For a deterministic application-level safety budget, this review proposes `MAX_SIDE = 8192` and `MAX_PIXELS = 16,777,216` (8192²). Reject if either dimension exceeds the side cap or if the product exceeds the pixel cap. These values are a **proposed app policy**, not measured browser/GPU limits and not claimed to match all browsers or devices.
5. Derive the committed transform from the rounded backing dimensions: `scaleX = backingW / cssW`, `scaleY = backingH / cssH`. This maps the full CSS logical extent exactly to the integer backing extent. For non-integral products, the effective scale can differ slightly from the sampled DPR; that is intentional under this policy. An implementation choosing exact DPR instead must explicitly document possible fractional edge coverage and test the alternative.
6. A conversion failure returns a typed non-renderable result and causes zero backing resize, allocation, viewport mutation, transform mutation or draw. Do not coerce invalid DPR to 1, clamp overflow silently, or resurrect an earlier tuple.

The proposed app cap is conservative and reviewable, but not canonical: a product decision must choose limits for the target Canvas/WebGL implementation and memory budget. The adapter must also distinguish dimension limit from total-pixel limit. A browser may have lower runtime limits; failure to allocate remains a separate operational failure even after this arithmetic guard passes.

## Ten numeric expected tuples

Tuple notation: `(cssW, cssH, dpr) -> (rawW, rawH) -> (backingW, backingH, scaleX, scaleY, disposition)`. Scales are rounded here for display only; calculation uses full precision. All valid cases have CSS style size exactly `cssW × cssH`, backing attributes exactly the integer pair, viewport `(0,0,backingW,backingH)`, and transform `scaleX/scaleY` from that same tuple.

| # | Input | Raw pixel extent | Expected backing / transform | Expected disposition |
|---:|---|---|---|---|
| 1 | `(640,480,1)` | `(640,480)` | `(640,480,1,1)` | accept |
| 2 | `(320,240,1.25)` | `(400,300)` | `(400,300,1.25,1.25)` | accept |
| 3 | `(101,51,1.5)` | `(151.5,76.5)` | `(152,77,1.504950495,1.509803922)` | accept; ties upward |
| 4 | `(100,100,0.75)` | `(75,75)` | `(75,75,0.75,0.75)` | accept; fractional DPR below 1 |
| 5 | `(1,1,0.1)` | `(0.1,0.1)` | `(0,0,—,—)` | reject; rounds below minimum 1 |
| 6 | `(0,480,1)` | `(0,480)` | `(—,—,—,—)` | reject; zero CSS width suspends |
| 7 | `(-1,480,1)` | `(-1,480)` | `(—,—,—,—)` | reject; negative CSS width |
| 8 | `(320,240,0)` | `(0,0)` | `(—,—,—,—)` | reject; zero DPR |
| 9a | `(320,240,NaN)` | `(NaN,NaN)` | `(—,—,—,—)` | reject; non-finite DPR |
| 9b | `(320,240,+Infinity)` | `(+Infinity,+Infinity)` | `(—,—,—,—)` | reject; positive infinity |
| 9c | `(320,240,-Infinity)` | `(-Infinity,-Infinity)` | `(—,—,—,—)` | reject; negative infinity |
| 10a | `(4096,4096,1)` | `(4096,4096)` | `(4096,4096,1,1)` | accept; exactly 16,777,216 pixels |
| 10b | `(8193,1,1)` | `(8193,1)` | `(—,—,—,—)` | reject; side > 8192 |
| 10c | `(4097,4096,1)` | `(4097,4096)` | `(—,—,—,—)` | reject; area > 16,777,216 |

The ten numbered groups include all invalid numeric classes requested; rows 9a–9c and 10a–10c expand the grouped special-value and boundary cases. CSS height symmetry must be tested too (e.g. zero/negative height and a side-cap violation on height), even though the table uses width for the asymmetric invalid cases.

## Atomic CSS / backing / transform commit

A browser DOM does not offer a multi-property transaction for CSS style, canvas backing attributes and graphics state. “Atomic” therefore means **draw-gated logical commit**:

1. Validate and stage the complete immutable tuple; no DOM/canvas/viewport/transform mutation yet.
2. Fence prior resize/RAF work by monotonically advancing the size generation.
3. Suppress drawing while applying CSS logical dimensions, backing width/height, viewport, and transform from the staged tuple.
4. Reinitialize 2D context state after backing attribute assignment (standard Canvas behavior to account for; not evidenced by a project adapter in this repository inspection).
5. Publish the accepted tuple/generation only after all required state is installed. Resume draw only when CSS, backing, viewport and transform all identify that one tuple. If a stage fails, remain suspended; never draw a mixed tuple and never claim rollback is guaranteed by the platform.
6. A DPR-only change creates a new complete tuple even if CSS dimensions are unchanged. The observer/adapter must have an explicit DPR-change sampling mechanism; the proposed scene schema does not provide one.

For CSS canvas style use the logical CSS extents (not backing dimensions); for the backing store use the rounded integer extents; for the transform use the effective `scaleX/scaleY` above. The WebGL viewport uses backing pixels. Do not set CSS dimensions to backing dimensions, apply DPR twice, or use an old transform with new backing dimensions.

## Evidence and limits

- Candidate architecture status/schema: `docs/architecture/scene-view-v1-contract.md:1-3,11-13,18-28,38-44`.
- Candidate fixture scope and viewport checks: `tests/scene_view_contract.rs:1-4,119-149`.
- Baseline renderer: `src/render.rs:11-25,34-44`.
- Parent R8/R9 precedence and unresolved seams: `docs/reviews/scene-view-r8-r9-dpr-fu.md:14-20,22-37,61-65`.
- No browser, GPU, npm, network Git, device, deployment or dynamic tests were used or claimed. No original source file was changed. The candidate fixtures/tests are not evidence of CSS/DPR conversion.

## Open follow-ups

1. Decide and document whether effective rounded scale (`backing/css`) or exact sampled DPR is the intended transform policy.
2. Ratify the app-level side/area budget against actual target browser and renderer constraints; keep runtime allocation failure separate.
3. Specify DPR-only resampling and measurement freshness in the adapter; ResizeObserver-only delivery is not proven sufficient by the schema.
4. Implement the adapter and a deterministic host-side conversion/commit oracle before claiming runtime acceptance.

## Child prompt dispatch status

Three independently owned, executable follow-up prompts are preserved (not dispatched):

- `agent-prompts/r8r9-pixel-validation-b2/DG-SV-R8R9-ROUNDING-ORACLE-FU-20261121-A.md` — independent IEEE-754 and rounding oracle.
- `agent-prompts/r8r9-pixel-validation-b2/DG-SV-R8R9-PIXEL-BUDGET-FU-20261121-B.md` — independent side/area-cap boundary review.
- `agent-prompts/r8r9-pixel-validation-b2/DG-SV-R8R9-CSS-BACKING-ATOMICITY-FU-20261121-C.md` — independent CSS/backing/viewport/transform commit-seam review.

Canonical child dispatch was not performed. The current projmgrauth tool surface exposes `ocp_prompt_catalog` as read/search only and `ocp_task_create` requires an already published `promptId`; neither a prompt create/publish action nor `ocp_task_dispatch` is exposed. No promptless tasks were created, and no shell, browser, legacy queue or substitute dispatcher was used. The operator handoff is recorded on `.wsbridge:detail-note` (note `ec1e7ccc-1d7e-45bc-ab9e-1c2c8d9c45a9`).

The parent task's own current dispatch is confirmed delivered: OCP events for attempt `03d4bde9693d4867be9a431b0d1d97c4` show `dispatch` then `start`, with state `running`. The earlier `a88e60cee72b4b80aca529fbfda66f83` attempt failed before delivery because fleet recovery required one safe target removal but zero non-active targets were proven recyclable; the subsequent attempt succeeded.
