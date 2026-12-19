---
id: T149
title: Dimension checks in expect - distance between selected features
status: ready
priority: 2
depends: [T135]
---

## Goal
An agent that models from a drawing checks single dimensions too: a hole spacing, a wall
thickness, a slot width. With build123d it writes extra measuring code for each. cadai has
`expect(part, volume=, mass=, bbox=, tol=)` (T135) for whole-part values; it cannot yet check
one dimension between two features. Add that, so one eval checks the drawing's key sizes
(see `docs/vision.md`, "Competitive advantage", fewer turns).

## Acceptance criteria
- A number function `distance(a, b)` (minimum distance) for faces, edges, vertices or shapes
  and their selections (`part.face("<X")`, `part.edges(type="circle")`), and, where both are
  parallel planes, their plane distance.
- `expect(value, expected, tol=...)` on a number: the same non-fatal report line as the shape
  form (measured value, expected value, difference, at the line/col of the `expect`).
- Errors: an empty or ambiguous argument, a non-number expected value; clear hint.
- Checks: analytic distances (box faces, two hole axes by pattern spacing, wall of a shell),
  pass and fail report lines, positions, errors.

## Research
(empty)

## Result
(empty)
