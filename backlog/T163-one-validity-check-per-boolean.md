---
id: T163
title: One validity check per boolean result
status: done
priority: 5
depends: [T144]
touches: [cad-kernel]
---

## Goal
T144's profile of a plate with 400 holes: after the pattern fix, most of the time is
`BRepCheck_Analyzer` on the same result, run up to 4 times (shim: General Fuse result and merged
result; Rust: `checked_or` and `metrics`). On a face with 400 inner wires each run takes ~0.26 s
(`BRepCheck_Face::OrientationOfWires`). Check each result once and reuse the answer. This also
gives T144's 0.95 s grid-tool limit more margin under parallel gates.

## Acceptance criteria
- `metrics` of a shape that `checked_or` already validated does not run `BRepCheck_Analyzer`
  again (a kernel check counts analyzer runs, or compares cached vs fresh validity).
- The 20×20 grid plate of `crates/cad-lang/tests/pattern_single_boolean.rs`: measure before, and
  a new check with a limit at least 1.5× faster than today (debug test, 2.96 s with T144).
- An invalid result is still an error (existing checks stay green).

## Research
- Profile (release CLI, `sample`): the grid plate runs the analyzer 4 times on the 400-hole
  result, ~0.21 s each (mostly `BRepCheck_Face::OrientationOfWires`): General Fuse result,
  merged result (`UnifySameDomain`), Rust `checked_or`, `metrics`. Boolean itself ~0.36 s.
- Before (this machine, debug test): eval 2.07 s wall, 2.15–2.19 s CPU.
- Approach: the shim `Shape` keeps the analyzer verdict with the `TopoDS_Shape` it was made
  on (`IsEqual`: same TShape, location, orientation). `is_valid` and `metrics` use it. The
  boolean records its own verdict on the result. A copy whose `shape` changes is checked
  again, because the key no longer matches.
- When `UnifySameDomain` merges nothing it returns its input, an exact copy of the General
  Fuse result. If that result is valid, the merged try needs no second analyzer run and no
  volume comparison. The grid plate takes this path: 1 analyzer run instead of 4.
- The one in-place edit of a result (`repair_loose_pcurves` in the fillet) clears the verdict.
- A global atomic counter counts analyzer runs (`cad_kernel::analyzer_runs`, test hook).
- Prototype: eval 1.16 s wall (1.79×).
- Timing check on process CPU time (`getrusage`) in a one-test file: parallel gates change
  wall time but not the CPU time of the work.
- Rejected: skipping the General Fuse check when the merged try is valid. When the General
  Fuse result is invalid, the code reruns the boolean with split seams. Skipping the check
  changes results, not only speed.
- Rejected: Rust-side `OnceCell` only. It saves the `metrics` run, but not the shim's own
  runs.

## Result
- Shim `Shape` keeps the analyzer verdict keyed by its `TopoDS_Shape` (`IsEqual`). `is_valid`,
  `metrics` and the fillet/corner fallbacks reuse it. The boolean records the verdict of its
  result. A merge that changed nothing reuses the General Fuse check. Every analyzer call
  goes through one counted helper (`cad_kernel::analyzer_runs`).
- Grid plate: 4 analyzer runs → 1. Debug test eval 2.07 s → 1.16 s wall (1.79×), CPU
  2.15 s → ~1.2 s idle, 1.25–1.5 s per run at load 11–15. Release CLI eval 1.47 s → 0.81 s.
- Checks: `cad-kernel/tests/validity_once.rs` (counter), `cad-lang/tests/grid_plate_cpu.rs`
  (fastest of 3 runs < 1.43 s CPU).
- Known limits: an in-place edit of a stored result must clear `checked` (today only
  `repair_loose_pcurves` does that). The `IsEqual(input)` shortcut assumes that
  `UnifySameDomain` does not change its input's inner data when it merges nothing.
