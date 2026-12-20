---
id: T163
title: One validity check per boolean result
status: ready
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
(empty)

## Result
(empty)
