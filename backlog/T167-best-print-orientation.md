---
id: T167
title: best_orientation - pick the print orientation with the least support
status: ready
priority: 3
depends: [T162]
touches: [cad-lang, grammar]
---

## Goal
`printability(part, ...)` (T162) reports overhangs and support area for one `up` direction.
An agent that prints a part also needs to know which way to put it on the bed. cadai has the
exact faces, so it can try every stable flat-face orientation and name the best one, instead
of the agent guessing and re-running `printability` per direction.

## Acceptance criteria
- `best_orientation(part, nozzle=0.4, max_overhang=45, bed=[x, y, z])` returns a direction
  (a vector usable as `up=` of `printability`) and the observation lists the candidates: each
  stable flat-face orientation (a planar face on the convex hull whose outward normal can
  point down, with the centre of mass above the face) with its support area and height.
- The pick has the least support area; ties go to the lower height.
- Checks with analytic answers: a T-shape (best: bar on the bed, support 0), a box (6
  candidates, support 0 each, pick = lowest height), an L-bracket, a part whose only flat face
  is too small to be stable (a cone tip). Oracle: formulas next to the values.
- A part with no flat face gives a clear error that says what to try.

## Research
(empty)

## Result
(empty)
