---
id: T085
title: Fillet error names two edges closer than twice the radius
status: ready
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
Filled in phase 2.

## Result
Filled when closing: what was built, numbers, known limits.
