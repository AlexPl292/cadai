---
id: T122
title: A fillet whose only fault is a mis-parametrised edge curve gives a solid
status: ready
priority: 1
depends: []
---

## Goal
OCCT's `BRepFilletAPI_MakeFillet` can return a solid that `BRepCheck_Analyzer` accepts,
with the right volume, but with one edge whose 3D curve has a wrong parameter range (its
ends lie far from its vertices). The edge and its vertices then get a tolerance of tens of
mm. cadai's guard ("faces do not close up", tolerance > radius / 4) rejects the result and
says "try a smaller radius", which never helps: the fault appears at R1 and R3 alike. This
blocks ModelMania 2003 Phase 1 ("ALL FILLETS R3"): the R3 fillet of the hub face rim fails
where a 10 thick arm bends into an R20 boss.

Reproducer (top face rim of an arc band merged with a boss; plan on XY, height 10):

```
xc = -35.5
R = (xc * xc + 47 * 47 - 400) / (94 - 40)
zc = -47 + R
t = atan2(-xc, zc)
band = polyline([[-60, -47], [xc, -47], arc([xc + R * sin(t / 2), zc - R * cos(t / 2)], [xc + R * sin(t), zc - R * cos(t)]), [xc + (R - 10) * sin(t), zc - (R - 10) * cos(t)], arc([xc + (R - 10) * sin(t / 2), zc - (R - 10) * cos(t / 2)], [xc, -37]), [-60, -37], [-60, -47]])
body = extrude(band, 10) + cylinder(20, 10)
result = body.edges(">Z").fillet(1)
```

The outer band arc (R ≈ 56.84) is internally tangent to the R20 boss; the inner arc
(R ≈ 46.84) meets the boss circle at a concave corner.

## Acceptance criteria
- The reproducer with radius 1 and with radius 3 gives a valid solid. Its largest edge and
  vertex tolerance is at most 1e-3 (the broken edge is repaired, not only accepted).
- Its volume matches an independent value within 1e-6 relative. Provenance: the filleted
  top of a vertical prism has, at height z in [10 − r, 10], the cross-section of the plan
  profile offset inward by d(z) = r − sqrt(r² − (z − 10 + r)²) (rounded at the reflex
  corners, sharp at the convex ones), so V = area · (10 − r) + ∫ A(−d(z)) dz. Compute
  A(δ) with an independent 2D offset (build123d `offset` of the plan face, or an analytic
  formula), integrate by a converged quadrature, and write the script in `oracle/`.
- Every existing check of the "faces do not close up" guard stays green: a result whose
  faces really do not close up is still an error.

## Research
Found in the Plan dry run of ModelMania 2003 (2026-12-19), not yet researched in depth.
- Raw `BRepFilletAPI_MakeFillet` on the reproducer (cadai STEP export) with Homebrew OCCT
  7.9.3 and with the oracle's OCP 8.0.1: `IsDone`, `BRepCheck_Analyzer` valid, volume
  20248.6486 (r = 1) and 19783.5 (r = 3) in both. Largest tolerance 42.8733 (r = 1),
  49.7044 (r = 3).
- The loose edge (r = 1): a circle (fillet boundary on the top face, R 47.84 about
  (−35.5, 9.84)) with vertices at (−35.5, −38, 10) and (2.8275, −18.7884, 10), angles
  ≈ 4.71 and 5.64 rad on that circle, but the edge's parameter range is 6.234..7.164.
  Both vertices also have tolerance 42.87.
- Tried: drop the 3D curve, `BRepLib::BuildCurve3d` + `SameParameter` on the loose edge,
  then `BRepLib::UpdateTolerances` → tolerance stays 42.87 (vertex tolerances do not
  shrink this way). Next to try: fix the edge range from its vertices
  (`BRep_Builder::Range`), `ShapeFix_Edge::FixSameParameter`, `ShapeFix_Shape` with reset
  tolerances, or rebuild the edge from its pcurve on the top face.
- The band alone (no boss) fillets fine at r = 1 (9147.94); the boss union is needed.

## Result
