---
id: T078
title: Fillet a pocket corner against a boss wall
status: ready
priority: 3
depends: []
---

## Goal
A pocket that ends at a boss has vertical corner edges where a straight pocket wall meets
the boss cylinder. A fillet of such a corner fails in cadai at every radius (R0.2 too) and
for every boss rotation, while raw OCCT `BRepFilletAPI_MakeFillet` on the same geometry
built by build123d works for boss rotations 0° and 90° (and fails for 180° and 270°). So the
failure depends on how the cylinder face is parametrized, and cadai's shape pipeline makes
it worse than plain OCCT. The error hint says "smaller radius", which cannot help.
Found in a dry run of ModelMania 2013 Phase 1 (arm pocket ending at the Ø20 bosses, R1.5
red fillets): the two pocket corners at the left boss failed at every radius. With that
boss built as `cylinder(10, 20).rotate(180)` all fillets worked, 24825.3 mm³ vs official
24787.49 (0.15 %).

## Acceptance criteria
- Reproducer (language test), for `a` in 0, 90, 180, 270:
  ```
  base = box(60, 40, 12, center=true).move(15, 0, 6) + cylinder(10, 20).rotate(a)
  pk = rect(30, 16, center=true).move(20, 0) - circle(10)
  p = base.pocket(pk.move(0, 0, 12), 9)
  f = p.fillet(p.edges("|Z", min_z=7.4, max_z=7.6, max_x=7), 1.5)
  ```
  `f` is a valid single solid with volume 27581.0527 ± 0.01.
  Provenance: unfilleted volume 27539.8398 (60·40·12 + π·10²·8 − 9 · pocket area, pocket
  area by numeric integration); each corner adds 9 · 2.289604 mm² (corner region between the
  line y = 8, the circle r = 10 and the R1.5 ball: triangle minus two circular segments).
  build123d + `BRepFilletAPI_MakeFillet` gives 27581.052685 at rotations 0 and 90.
- Same reproducer with only the edge at (6, 8, 7.5): volume 27560.4463 ± 0.01 (oracle as
  above, one corner).
- No regression: every existing fillet and chamfer check stays green.

## Research
Filled in phase 2.

Plan-phase notes:
- `ShapeFix_Shape`, `BRepBuilderAPI_Copy`, `ShapeUpgrade_ShapeDivideClosed` (1, 2, 4
  points), `ShapeUpgrade_ShapeDivideAngle(90°)` and `UnifySameDomain` on the build123d
  rot-180 shape do not make the fillet work.
- The failing build123d case (rot 180) has the wall face at u ∈ [6.643, 8.497], past 2π.
  Rot 270 fails too with u inside [0, 2π), so u range alone is not the cause.
- Rebuilding the wall face on a turned cylinder frame and sewing gave an invalid solid
  (the boss face above the pocket may share the surface; the wall is not a uv rectangle).

## Result
