---
id: T071
title: A cutting tool of several separate solids
status: ready
priority: 3
depends: []
---

## Goal
ModelMania 2026 Phase 2 (dry run) keeps three of four holes: `holes = cyl1 + cyl2 + cyl3`
fails with "`+` (union) gives 3 separate solids", and the hint tells to move the operands
together, which is wrong for holes. The holes are on faces at different heights, so one
`hole()` call cannot make them. Only a pattern may hold separate solids, so the agent had to
split the holes into a pattern plus a single cylinder and cut twice. build123d and CadQuery
let a tool be a compound of separate solids, so agents expect `a + b + c` or a list of tools
to work.

## Acceptance criteria
- `group(shapes)` (aliases `compound`, `tools`) takes a list of one or more shapes and
  returns their union as one value; the members may be separate (several solids), like a
  pattern. Overlapping members merge.
- Faces keep their `created_by` tags: after `part = plate - group([c1, c2])`,
  `part.edges(created_by=c2)` selects only the edges of the c2 hole.
- Checks (analytic):
  - box 60 × 40 × 10 minus `group` of three disjoint cylinders r = 3 through it: volume
    24000 − 3·π·9·10.
  - `group` of two disjoint boxes 1×1×1 and 2×2×2: volume 9, 2 solids.
  - `group` of two overlapping boxes 10×10×10 (second moved by 5 in X): volume 1500,
    1 solid.
  - Edges with `created_by=c2` after the cut: 2 circles of radius 3 (top and bottom rim).
- The one-solid rule stays: `part + group([a, b])` where `b` does not touch the part is an
  error, as for a pattern.
- Errors with position and hint: an empty list (at the call), an item that is not a shape
  (at the item), an argument that is not a list.
- The error for `a + b` of separate solids names `group([...])` and cutting one by one
  (`part - a - b`) in its hint.
- `cad spec` and the modeling skill mention it.

## Research

## Result
