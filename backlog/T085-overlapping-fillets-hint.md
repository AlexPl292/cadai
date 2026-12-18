---
id: T085
title: Fillet error names two edges closer than twice the radius
status: done
priority: 3
depends: []
---

## Goal
Two selected edges that bound one face closer than 2 × radius cannot both get the fillet:
the two rounds overlap on that face. OCCT fails ("did not finish" or an invalid result), and
cadai says "the edges fail only all together" and hints to fillet them in groups. That hint
misleads: the second group then fails on the narrowed face. cadai names such a pair only when
two parallel lines are exactly 2 × radius apart (the full-round case). Found in a dry run of
ModelMania 2021: the R3 flange rim fillet also took the Ø14 hole rims (5 mm strip, 6 mm of
fillets), and the R3 pocket-ceiling fillet met a 2.26 mm strip between the pocket wall and
the tube wall. Both gave the misleading hint.

## Acceptance criteria
In each failing case below the error is at `fillet`; the message names both edges of the pair
(their descriptions as in other fillet errors, e.g. "circle (radius 12)"), contains
"are <d> apart" with d the smallest distance between the two edges (exact numbers given per
case; provenance: analytic), and says that two rounds need 2 × radius. The hint contains
"below <d/2>" and does not contain "in groups".
- Concentric ring (convex, circles):
  `ring = cylinder(12, 10) - cylinder(7, 10)`, `ring.edges(">Z").fillet(3)`:
  edges "radius 12" and "radius 7", "are 5 apart", "below 2.5".
- Rib (convex, lines; gap not exactly 2r):
  `rib = box(40, 5, 10)`, `rib.edges(">Z", "|X").fillet(3)`: "are 5 apart", "below 2.5".
- Eccentric pocket floor (concave, gap varies):
  ```
  plate = box(60, 60, 10)
  p = plate.pocket(circle(20, at=[30, 30], plane=XY.offset(10)) - circle(16, at=[31, 30], plane=XY.offset(10)), 5)
  a = p.edges(created_by=p, min_z=4.9, max_z=5.1).fillet(2)
  ```
  edges "radius 20" and "radius 16", "are 3 apart" (20 − 16 − 1), "below 1.5".
- Following the hint works: the ring with `fillet(2.4)` and the pocket floor with
  `fillet(1.4)` are valid solids.
- No regression: the existing full-round hint for two parallel lines exactly 2 × radius apart
  keeps its text (existing checks), and existing fillet-diagnosis checks stay green.

## Research
- Current path (`eval.rs`, `Op::Fillet`): after a failed batch, cadai checks tangent
  contacts, junctions, slivers, then `edges_two_radii_apart` (parallel lines exactly 2r
  apart, full-round hint), then probes edges one by one and gives the "in groups" hint.
- Approach: new kernel query `narrow_gaps(shape, edges, max)`: for each face, the given edges
  on it; for each pair that does not touch, `BRepExtrema_DistShapeShape` gives the closest
  points P, Q and distance d. Keep the pair when d < max and the midpoint of P, Q lies on
  that face (projected onto its surface, `BRepClass_FaceClassifier` IN). Eval calls it with
  max = 2r (strictly below, so the exact-2r full-round case keeps its hint, which runs first)
  only for fillets, after the existing causes, before the probes; only when a smaller radius
  (below d/2) works for the same edges, so the gap is the cause.
- Rejected: distance between edge centres or radii (fails for eccentric circles and
  non-parallel lines); midpoint test omitted (a slot 3 wide with a rim fillet r2: the two
  rim edges are 3 apart across the void, but the rounds go away from each other).
- Edge cases: touching edges (a shared vertex, d = 0) are skipped; concentric circles have
  infinitely many closest pairs, any one works; a cylindrical face between two circles: the
  chord midpoint lies on the surface.
- Chamfer has the same overlap (two distances d > gap/2); out of scope (criteria are for
  fillets), noted in Result.

## Result
- Kernel `narrow_gaps(shape, edges, max)` (`BRepExtrema_DistShapeShape` per pair on a shared
  face; midpoint of the closest points must lie on the face).
- Fillet diagnosis, after the full-round check and before the per-edge probes: the narrowest
  pair (gap ≤ 2r) whose edges work alone, fail together, and work with 0.9 × gap/2 is named
  with its gap; the hint gives "below gap/2" and how to leave one edge out. At most 8 pairs
  tried; skipped for selections above 200 edges.
- Checks c533352 (4) + review check 8fe8d91 (exact 2r ring). ModelMania 2021: the flange
  rim + Ø14 hole rims (5 apart) and the pocket ceiling (2.2593 apart, analytic 2.26) are now
  named.
- Known limits: chamfers are not covered. When an edge already fails alone (a hole rim
  closer to the plate edge than r), the old per-edge message stays.
