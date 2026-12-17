---
id: T061
title: Spline segments in profiles
status: ready
priority: 4
depends: []
---

## Goal
Profiles today have only straight lines, three-point arcs and circles. Free-form outlines
cannot be drawn: the speaker wall mount (`bench/tasks/speaker-wall-mount`) asks for an embossed
heart on the side walls, and many ModelMania parts have smooth transitions. build123d has
`Spline(points, tangents=...)`; CadQuery has `spline()`. An agent needs a smooth curve through
points inside a `polyline` profile.

## Acceptance criteria
- A `polyline` item `spline(points, tangents=none)` draws an interpolating B-spline from the
  previous point through the given points (the last one is the end point). Optional
  `tangents=[start, end]` (2D directions) fix the end tangents.
- Checks (provenance next to the values):
  - collinear points give a straight segment: a rectangle whose one side is a spline through
    collinear points has the analytic area.
  - a closed outline with a spline is a valid face; its area matches build123d `Spline` with
    the same points and tangents (oracle value in the test).
  - with `tangents`, the edge tangent at the start equals the given direction (within 1e-6).
- The profile works with `extrude`, `pad`, `pocket`; edges select as `spline`.
- Golden eval part from the oracle (build123d): a plate with an embossed spline outline.
- Negative checks with line/col and a hint: fewer than one point; a point equal to the
  previous point; a spline outline that crosses itself (invalid face).
- `cad spec` and the modeling skill mention it.

## Research

## Result
