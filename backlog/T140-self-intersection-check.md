---
id: T140
title: Self-intersection check after sweep, loft and offset
status: ready
priority: 3
depends: []
---

## Goal
A twisted loft or a sweep along a too-tight path can self-intersect while `BRepCheck_Analyzer`
says valid (`docs/research-complaints.md`, opportunity 4: OCCT #1315, build123d #1474). cadai
checks self-intersection only for profile wires. Add a solid-level check where it is likely.

## Acceptance criteria
- After sweep, loft, offset/offset2d and shell: `BOPAlgo_ArgumentAnalyzer` (self-interference)
  or an equivalent check. A self-intersecting result is an error naming the op and the cause
  (path radius smaller than the profile, twisted sections, ...) with a hint.
- Checks: a sweep whose path curvature radius is smaller than the profile half-width; a loft
  with sections rotated by ~180°; both must fail with the error. Existing sweep/loft/offset
  checks stay green; measure the extra time on the golden evals and write it in Research.

## Research
(empty)

## Result
(empty)
