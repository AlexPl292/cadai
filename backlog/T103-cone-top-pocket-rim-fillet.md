---
id: T103
title: Pocket rim fillets on a conical top work
status: ready
priority: 2
depends: []
---

## Goal
A part with a conical top (a revolved section intersected with a plan extrusion) and a
pocket cut down from the top has convex rim edges: pocket wall plane or cylinder ∩ cone.
When a pocket wall runs into a tangent cylinder wall (a side line blended by an arc), the
rim is a tangent chain of a hyperbola and a spline. OCCT fails R1 on such a chain at every
radius (R0.2 too, one edge alone); build123d fails the same way on cadai's STEP export.
Which chains fail changes with the seam angle of the cone and with unrelated cuts (a centre
hole), so the failure looks numerical, not geometric. SOLIDWORKS fillets these edges: it is
ModelMania 2020 Phase 2 ("R1 ALL RED FILLETS" on channel arms). cadai's error says "fillet
the failing ones with a smaller radius", which cannot help, so an agent loops on radii.
Found in a dry run of ModelMania 2020 Phase 2.

## Acceptance criteria
Reproducer (tri-arm, arms 8° included angle, R30 blends, cone 22° to z = 6 at r = 41,
channels 3 deep walls / floor at z = 3):
```
h = 4
ap = 35 + 6 / sin(h)
w = (ap + 5) * tan(h)
arm = hull([circle(6, at=[-35, 0]), [5, w], [5, -w]])
t = ap * tan(h) / (sin(60) + 0.5 * tan(h))
plan = (arm + arm.rotate(120) + arm.rotate(240)).fillet2d(30, at=[[t * cos(120), t * sin(120)], [t, 0], [t * cos(240), t * sin(240)]])
sec = polygon([[0, 0], [44, 0], [44, 6 - 3 * tan(22)], [11, 6 + 30 * tan(22)], [11, 22], [0, 22]], plane=XZ)
body = extrude(plan, 22) & revolve(sec)
win = plan.offset2d(-3) - circle(11) - circle(7, at=[-35, 0]) - circle(7, at=[17.5, 30.3109]) - circle(7, at=[17.5, -30.3109])
p = body - extrude(win.move(0, 0, 3), 30)
rims = (p.edges(created_by=body, min_z=5) & p.edges(created_by=p)) - p.edges("|Z") - p.edges(radius=11)
result = rims.fillet(1)
```
(Today: 12 of 15 edges fail; `p.edge(type="other", min_x=14, max_x=17, min_y=17, max_y=20).fillet(0.2)` fails alone.)
- `rims.fillet(1)` gives a valid single solid. Its volume V satisfies
  V_p − Σ L_i · r² < V < V_p (r = 1, L_i = rim edge lengths, V_p = volume of `p`): a convex
  round at interior angle θ removes r² · (cot(θ/2) − (π − θ)/2) per unit length; a vertical
  wall under the 22° cone has θ ≥ 68°, so at most 0.51 · r². The bound is loose on purpose. If Research finds an
  oracle construction that build123d can fillet, use its volume instead (1e-6 relative).
- The same with the centre hole `p - cylinder(8, 30).move(0, 0, -1)` before the rims.
- The single edge above with radius 0.2 gives a valid solid.
- Regression: the 2 analytic rims of a rectangular pocket in a revolved cone (seam crossed)
  still work: `c = revolve(sec)`, `q = c - extrude(rect(20, 16, plane=plane([15, -8, 3], Z)), 30)`,
  `(q.edges(min_z=5) - q.edges("|Z") - q.edges(min_z=21) - q.edges(radius=44)).fillet(1)` valid.
- If Research proves that no kernel-side fix works: split per constitution rule 7; the first
  part makes the error say that the radius is not the cause (a tenth of it fails too) and name
  a construction that works, and this task's fillet criteria stay open.

## Research
Leads from the Plan dry run (not proven):
- `ShapeUpgrade_ShapeDivideClosed`, `ShapeUpgrade_UnifySameDomain`, `ShapeFix_Shape` before the
  fillet do not help (OCP, single edge R1).
- `cone()` primitive instead of `revolve`: same 4 edges fail (with the centre hole).
- Suspect: the hyperbola rim (exact) and the boolean's spline rim (approximated cylinder ∩
  cone) meet nearly but not exactly G1, so the fillet propagates over a chain whose surfaces
  do not match. Test: compare the tangents at the shared vertex; try a tighter boolean
  (fuzzy value, `SetRunParallel(false)`, `BOPAlgo_Options::SetFuzzyValue`), or rebuild the
  spline rim (`BRepLib::BuildCurves3d` with a tighter tolerance) before the fillet.

## Result
