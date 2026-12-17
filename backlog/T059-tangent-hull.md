---
id: T059
title: Tangent outline of circles (hull)
status: ready
priority: 5
depends: []
---

## Goal
Lever and arm parts join two bosses of different size with lines tangent to both circles:
ModelMania 2009 Phase 1 (Ø60 and Ø25 joined by tangent lines), 2010 Phase 1 lower view (R25
and R12). An agent must compute the tangent points with trigonometry; a sign error gives a wrong
part with no error. A convex hull of circles and points gives this outline directly.

## Acceptance criteria
- `hull(items)` (alias `convex_hull`, `belt`): the convex hull profile of a list of circles
  (`circle(r, at=...)`) and points `[x, y]`, on the plane of the circles (default `XY`). The
  boundary is circle arcs and tangent lines.
- Analytic checks (provenance next to the values):
  - two circles r 10 at distance 50 → area π·100 + 50·20.
  - circles r 30 at [0, 0] and r 12.5 at [125, 0] → area from the closed form of the belt of two
    circles (tangent angle asin((30 − 12.5)/125)), written in the test.
  - a circle that lies inside another adds nothing (area of the big circle).
  - three points → triangle area.
- The profile works with `extrude`, `pad`, `pocket`.
- Golden eval part from the oracle (build123d `make_hull` or hand tangent lines): a 2009-like arm
  outline extruded 6.
- Negative checks with line/col and a hint: fewer than two items; items on different planes;
  all items on one line with no area.
- `cad spec` and the modeling skill mention it.

## Research

## Result
