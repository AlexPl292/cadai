---
id: T088
title: Fillet error names a narrow overhang ledge at the end of the edges
status: done
priority: 3
depends: []
---

## Goal
A tang (a plate extruded from a front sketch) that stands on a turned body overhangs the
round shoulder at its corners: at the tang foot, the tang reaches 1.12 mm past the shoulder rim.
The overhang leaves a small face that faces down (area 2.21, at most 1.12 wide). An R2 fillet of the tang outline
fails: its ends would have to run over that ledge. R1 works, R2 fails, in cadai and in
build123d. Today the error says "fillet the failing ones with a smaller radius". The
drawing needs R2, so the agent is stuck. A way that works: round the tang edges on the
tang before the union (`tang = tang0.fillet(...)`, then `lower + tang`). A shoulder that covers the tang
corners (radius 18) also works. Found in a dry run of ModelMania 2016 Phase 1 (clevis: revolved
R20 body, 12 thick tang with R14 end, all R2 red fillets).

## Acceptance criteria
Reproducer (the last statement fails):
```
outline = hull([circle(20, plane=XZ), circle(14, at=[0, 44], plane=XZ)])
half = outline & rect(30, 46, plane=plane([0, 0, -20], normal=[0, -1, 0]))
lower = revolve(half)
upper = outline & rect(60, 40, plane=plane([-30, 0, 26], normal=[0, -1, 0]))
tang = extrude(upper, 12, symmetric=true)
body = lower + tang
f = body.fillet(body.edges("#Y", min_z=27), 2)
```
- `f` is an error at `fillet`. The message names a narrow face at the end of the failing
  edges: a point with |x| within 0.3 of 16.3, |y| within 0.5 of 4.5, z within 0.1 of 26.
  It also gives the face width as a number between 0.9 and 1.3, and says that it is
  narrower than the radius 2.
- The hint names the statement `tang` and says to round its edges before the union
  (the text contains `tang` and "before").
- The way of the hint works: the reproducer with `tang0 = extrude(upper, 12, symmetric=true)`,
  `tang = tang0.fillet(tang0.edges("#Y", min_z=27), 2)`, `f = lower + tang` is a valid
  solid. Its volume equals the build123d volume (`oracle/measure.py`) within 1e-6 relative.
  (Seen in the dry run: build123d `.volume` 54672.9936; cadai showed 54673.4. Research must explain
  the gap before it fixes the expected value.)
- No false alarm: with `body = lower + cylinder(18, 4).move(0, 0, 22) + tang` (the shoulder
  covers the tang corners), the same R2 fillet works (valid solid).
- No regression: the existing fillet diagnosis checks (sliver, narrow gaps, mixed
  convexity, earlier-round contact) still pass (the gate covers them).

## Research
- Cause: at z = 26 the tang corner (16.61, ±6) lies 1.05 outside the shoulder rim
  (r 16.61). The tang foot leaves 4 small faces that face down (area 2.21, at most 1.12 wide
  along y = ±6). The R2 round of each side line must end on such a face and has no room.
  R1 works, R2 fails; a shoulder r 18 (covers the corners) works, r 17 (0.7 ledge) fails.
  build123d fails the same way.
- Way out verified: round the tang alone, then `lower + tang` (cadai and build123d valid).
- Oracle: build123d `make_hull` puts the tangent points about 0.03 off (volume 7e-6 low).
  The oracle draws the outline from the exact tangent points. Then its turned body and tang
  equal the analytic sphere cap + frustum (44472.177968) and 12 × hull area (10336.743772)
  to 1e-11, and the rounded union is 54673.39368429736 (`measure.py`).
- Approach: kernel query `end_ledges(shape, edges, max)`. At each end vertex of a selected
  edge, take each face that holds the vertex but not the edge. Its width there = the
  distance from the vertex to the face edges that do not touch the vertex
  (`BRepExtrema_DistShapeShape`). Report it when it is below `max`.
  Language: after the edges that fail alone are known (fillet only), find a ledge narrower
  than the radius at their ends, and confirm that the failing edges work with 0.9 × the
  width. Then name the ledge, its width, and the statements that made the failing edges;
  hint: round them on that operand before the union, or widen the support.
- Rejected: reuse the sliver check (2·area/perimeter = 0.33 here; that check also needs a
  tenth of the size to fail, but R0.2 works here). Rejected: `narrow_gaps` (the ledge edges
  all touch each other).
- Edge cases: a ledge face that is the end face of a box edge (a plain box corner) is as wide
  as the box face: no alarm. A selection whose failing edges have no narrow end face: the
  old message.

## Result
- Kernel query `end_ledges(shape, edges, max)`: faces at an edge end that hold the end
  vertex but not the edge, with their width there (vertex to the face edges that do not
  touch it).
- Fillet error: after the edges that fail alone are known, a ledge narrower than the
  radius is named when (1) the failing edges work with 0.9 × the narrowest width and (2) the
  statement that made them holds the same edges and they round there with the full radius.
  Reproducer: 4 faces "about 1.0505 wide" at (±16.2753, ±4.5103, 26); "work with radius
  0.9454"; hint `tangr = tang.fillet(tang.edges(...), 2)`, then add `tangr`.
- Way out: valid, 54673.3936842976 vs oracle 54673.39368429736.
- Checks: 4 tests in `crates/cad-lang/tests/overhang_ledge.rs` (1 review check).
- Known limits: the edge match on the maker statement is by kind, length and centre; an edge
  that a later boolean shortened is not matched, so no ledge hint is given there (old message).
  The hint names one statement even when the edges carry several tags.
