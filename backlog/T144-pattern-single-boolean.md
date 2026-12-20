---
id: T144
title: One boolean for a whole pattern
status: done
priority: 4
depends: []
touches: [cad-kernel, cad-lang]
---

## Goal
Patterns of many holes are slow when each copy is a separate boolean (build123d #509, #1030:
builder mode thousands of times slower; `docs/research-complaints.md`, opportunity 9). cadai's
patterns (T056) should cut or fuse all copies in one multi-tool boolean.

## Acceptance criteria
- Pattern cuts/fuses use one `BRepAlgoAPI` call with all tools (or a measured better split).
- Checks: a plate with a 20×20 hole grid (400 holes): volume from the formula, and wall time
  under a limit written in the test (measure today's time first, set the limit ≥ 5× faster or
  explain in Research why not). Existing pattern checks stay green.

## Research
- Today: a pattern cuts once already (`plate - tool`). The slow part is the tool: `pattern`
  (eval.rs) fuses copy i into the growing result, so copy-by-copy work grows with the count
  (quadratic). The plate cut is one boolean with a compound of all copies.
- Measured before (release CLI / debug test): 20×20 grid tool 2.1 s / 4.74 s; grid plate
  3.6 s / 7.24 s; plate with a row of 400 holes 35.7 s / over the 60 s kernel window.
- Approach: kernel `union_all(&[shapes])` = one `BRepAlgoAPI_Fuse` with the first shape as the
  argument and the others as tools, through the same shim path as `boolean_op` (seam split
  retry, UnifySameDomain, tags of every operand). `pattern` calls it once and takes the result
  only if its volume is `count × V(copy)` within one copy's tolerance (a lost copy shows).
  Otherwise (copies overlap, or the run fails) it falls back to the copy-by-copy ladder with
  its checks and retries. A spent time window stops at once.
- Prototype: grid tool 0.4 s / 0.54 s (8.8× in the test); row plate 2.2 s CLI (16×); grid plate
  2.3 s / 2.96 s (2.4×). Why not 5× for the grid plate: after the change, the profile is the
  plate cut (one boolean in both versions, ~0.2 s) and `BRepCheck_Analyzer` on the result,
  whose top face has 400 inner wires (`BRepCheck_Face::OrientationOfWires` classifies wire
  pairs): the shim checks the General Fuse and the merged result, then `checked_or` and
  `metrics` check it again (~0.26 s each). So the grid plate limit is 5 s (old 7.24 s), and the
  5× limits sit on the grid tool (0.95 s = 4.74 / 5) and the row plate (7 s vs 35.7 s).
- Rejected: one compound of all copies as a single tool (General Fuse does not intersect
  sub-shapes of one argument, so overlapping copies would stay unfused); pairwise tree
  reduction (log depth, but still ~n booleans with their checks).
- Overlapping copies (e.g. a polar pattern of touching blades) pay one extra union before the
  fallback; their old cost is unchanged otherwise.

## Result
- Built (d5df9bf): `Kernel::union_all` (shim `union_all` + `ShapeList`; `boolean_shapes` now takes
  argument and tool lists, the two-shape form wraps it). `pattern` fuses all copies in one run
  and keeps the copy-by-copy ladder as the fallback for overlapping copies or a failed run.
- Numbers (debug test / release CLI, before → after): grid tool 4.74 → 0.54 s / 2.1 → 0.4 s;
  row plate of 400 holes over 60 s → passes / 35.7 → 2.2 s; grid plate 7.24 → 2.96 s /
  3.6 → 2.3 s.
- Checks: `cad-kernel/tests/union_all.rs` (6), `cad-lang/tests/pattern_single_boolean.rs` (3).
  Gate green, 31/31 evals.
- Limits: the grid plate is 2.4× faster, not 5× (Research: the plate cut and repeated
  `BRepCheck_Analyzer` runs dominate) → T163. The grid-tool limit 0.95 s has a ~1.7× margin over
  the single-thread time; heavy parallel load could push it over (review note).
