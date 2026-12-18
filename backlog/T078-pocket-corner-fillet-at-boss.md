---
id: T078
title: Fillet a pocket corner against a boss wall
status: done
priority: 1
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
Cause (probes in build123d/OCP on the reproducer and on cadai's STEP export):
- The fillet works only when the wall face lies on a surface whose natural normal points
  into the material, with the face REVERSED (build123d's pocket cut from the top: indirect
  frame, axis +Z). On the same geometry with the natural normal pointing out of the
  material and the face FORWARD (the boss's own face; or the tool cut from the floor up, as
  cadai's `pocket` does: direct frame, axis −Z) it fails at every radius.
- `ShapeCustom::DirectFaces` on the working build123d shape turns that face direct and
  FORWARD: the fillet then fails. So the face form alone decides it.
- At boss angle 0 cadai's boolean merge joins the wall with the boss face above the pocket
  (u ∈ [0, 7.21], one face): fails too.
- A whole-shape mirror (fillet the mirror image, mirror back) keeps the same pass/fail
  pattern: no help.

Chosen approach: when the fillet fails, retry once on a copy where every non-planar
elementary face (cylinder, cone, sphere, torus) next to the picked edges gets the opposite
form: surface `UReversed()` (u → 2π − u), pcurves mirrored the same way, face orientation
reversed. Done with a `BRepTools_Modification` subclass run by `BRepTools_Modifier` (like
`ShapeCustom_DirectModification`, which does the opposite), so shared edges and seams
stay consistent. Tags follow through the modifier's `ModifiedShape`. Geometry is unchanged,
so the result has the same volume.

Rejected:
- Change `pocket` to cut from the top: fixes only the tool-made faces, not the boss face
  (angles 180, 270 fail in build123d too).
- Hand rebuild of the face with `BRep_Builder` (Python probe): invalid solids where the
  wall shares its surface with the boss face above.

Edge cases: faces with a seam (full boss faces) — the modifier handles closed edges;
chamfer uses the same retry.

Second attempt (owner decision), chosen approach: no reframing. When
`BRepFilletAPI_MakeFillet` fails or gives an invalid shape, and every picked edge is a
straight line between two faces parallel to it (planes, or cylinders with a parallel axis)
with planes square to it at both ends, the fillet section is the same along the edge. Then
the fillet is exact as a 2D corner piece (corner point, along face 1 to the tangent point,
the fillet arc, along face 2 back) extruded over the edge, fused for a concave edge and cut
for a convex one (`ChFi3d::DefineConnectType`). The arc centre is the intersection of the
two face curves offset by r (lines or circles, `Geom2dAPI_InterCurveCurve`), nearest to the
corner. Guards: tangent lines strictly inside their faces at 3 heights; pieces of two edges
must not touch (that is a full round, T068); result valid, same solid count, volume change =
sum of the pieces. At the end vertices, faces on the same surface as a side face (the boss
face above the wall) are allowed.
- Face test: `BRepExtrema_DistShapeShape` and the 3D `BRepClass_FaceClassifier` miss points
  on a face whose u range runs past 2π (angle 0: u ∈ [0, 7.21]); a uv classifier with u,
  u ± period works.

Plan-phase notes:
- `ShapeFix_Shape`, `BRepBuilderAPI_Copy`, `ShapeUpgrade_ShapeDivideClosed` (1, 2, 4
  points), `ShapeUpgrade_ShapeDivideAngle(90°)` and `UnifySameDomain` on the build123d
  rot-180 shape do not make the fillet work.
- The failing build123d case (rot 180) has the wall face at u ∈ [6.643, 8.497], past 2π.
  Rot 270 fails too with u inside [0, 2π), so u range alone is not the cause.
- Rebuilding the wall face on a turned cylinder frame and sewing gave an invalid solid
  (the boss face above the pocket may share the surface; the wall is not a uv rectangle).

## Result
Done (second attempt, c745ab6). A fillet fallback in `edge_feature` (shim.cpp,
`corner_fillet`/`corner_piece`): straight edges between planes/cylinders parallel to them,
with square planes at the ends, get the exact fillet as an extruded 2D corner piece (see
Research). Both checks pass at angles 0/90/180/270 (27581.05 / 27560.45). Gate green, 25/25
evals, the T068 full-round errors stay errors (touching pieces are rejected).
- ModelMania 2013 Phase 1, written without the `rotate(180)` workaround: the corners first
  (`p3.fillet(vt, 1.5)`), then the floor edges → 24825.3 mm³ (official 24787.49), as with
  the workaround.
- Known limits:
  - The fallback runs only when every picked edge is of this kind. One `fillet` with floor
    edges and corner edges together still fails; the error says to fillet in groups.
  - Chamfer has no such fallback.
  - When the fallback declines, the hint still says "smaller radius".
- Review: 3 minor. (1) A fallback exception replaced the fillet error → caught, original
  error kept (no input found that throws there, so no check). (2) Invalid MakeFillet result
  returned when the fallback declines: Rust validates it (`is_valid`), no change. (3) Hint
  text: known limit above.

History of the first attempt (blocked): the fix budget was spent; the checks of 67a924a stayed red at boss angles 0 and 270.

Owner decision 2026-12-18: keep the checks of 67a924a and try again with a new fix budget.
Start from the reframe retry (fixes 90/180) and find a different approach for 0/270, where
the wall lies on the boss's own surface (e.g. split that face at the pocket floor/top before
the fillet, or rebuild the corner with a fillet made on a reframed local copy and glued back).
If this attempt also fails, mark the task blocked again and write `STOP` for the owner.

What the attempt showed (implementation reverted):
- Two kinds of wall. At angles 90 and 180 cadai's wall face comes from the pocket tool
  (axis −Z, direct, FORWARD). At 0 and 270 it lies on the boss's own surface (axis +Z,
  shared with the boss face above the pocket; at 0 merged with it into one face, u ∈ [0, 7.21]).
- Retry that works for tool-made walls: on a fillet/chamfer failure, run a
  `BRepTools_Modifier` with a `BRepTools_Modification` (`ReframedFaces`) over the
  cylinder faces next to the picked edges. Each gets a new `Geom_CylindricalSurface` with
  the same axis: a FORWARD face gets the mirrored frame (u' = umax − u, `YReverse`, face
  and wires reversed), a REVERSED face a turned frame (u' = u − umin); origin moved to
  vmax (v' = v − vmax); pcurves move by the same `gp_Trsf2d`. Tags follow
  `ModifiedShape`. Result: angles 90 and 180 give 27581.05 (oracle), and the ModelMania
  2013 Phase 1 model works as written (24825.3 mm³ vs official 24787.49).
- Boss-surface walls (0, 270) still fail after the same retry, also when the boss face
  above is reframed too. After reframing, the 270 wall has the same frame, u range,
  v range and orientation as the working build123d wall (rot 90), and the wall edges are
  the same lines and circles. The remaining difference is outside the wall (the boss face
  above it, plane frames, wire order); not found.
- No help on the failing shapes: `ChFi3d_Polynomial`/`QuasiAngular`, `SetParams`,
  `BRepBuilderAPI_NurbsConvert`, clearing regularity flags, a whole-shape mirror.

Next to try:
- Split T078: part 1 = the reframe retry with checks at angles 90, 180 and the 2013
  pocket shape (it fixes the real model); part 2 = boss-surface walls. The checks of this
  task assert all four angles, so a split needs a decision on these committed checks.
- For part 2: read OCCT `ChFi3d_Builder` sources (not installed locally) for the
  "did not finish" cause; try reframing every face at the corner vertices, including the
  planes; try rebuilding the wall as a separate face (not on the boss surface) by
  cutting the pocket a second time with the tool alone.
