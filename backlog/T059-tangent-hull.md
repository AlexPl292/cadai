---
id: T059
title: Tangent outline of circles (hull)
status: done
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
- Approach: compute the hull in Rust as a closed path (`Segment::Line` + `Segment::Arc`) and
  build it with `Kernel::make_profile`. No new kernel call. A circle item is recognised from
  `Kernel::edges`: one full `circle` edge gives centre and radius. A point is a disk of
  radius 0.
- Algorithm: gift wrapping over disks. Drop disks inside another disk (equal ones: keep the
  first). Start at the disk with the smallest x − r, travel direction −Y. From the current
  disk, each other disk gives one outer tangent with the hull on the left (normal
  n = a·u + b·u⊥right, a = (r1 − r2)/d); keep tangents with every disk on the left; take the
  smallest left turn, on a tie the farthest disk (collinear disks are skipped). A disk may
  appear twice on the hull (big disk between two small ones), so stop when the first tangent
  comes back, not when the first disk comes back. Arcs: from the arrival to the departure
  normal, through the mid angle.
- Plane: every circle on one plane (same rule as the T058 booleans); points are in the
  coordinates of that plane; `plane=` (default XY) when no circle is given.
- Errors at the call name: fewer than 2 items, no area (only points, all on one line, or one
  point). At the item: a profile that is not one full circle, a non-2D point, another plane.
- Rejected: build123d's way (`make_hull` in Python, not available in Rust); OCCT has no
  hull of circles; a polygon hull of sampled points (wrong arcs, many edges).

## Result
- `hull(items, plane=)` [convex_hull, belt]: convex hull of circle profiles and 2D points as
  one profile of tangent lines and arcs. Pure Rust (`crates/cad-lang/src/hull.rs`, gift
  wrapping over disks) + `Kernel::make_profile`; no new kernel call.
- Checks: 15 language tests + 1 review check, 1 CLI spec/skill test, golden part
  `hull_lever_arm` (build123d `make_hull`, V = 37223.0753; analytic 37223.0759). Gate green,
  20/20 evals, GBNF pytest 20/20.
- Limits: items are full circles and points only (no arcs, polygons or other profiles);
  near-tangent ties use 1e-9 tolerances; a walk that does not close is an error, not a guess.
