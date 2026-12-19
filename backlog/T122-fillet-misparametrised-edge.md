---
id: T122
title: A fillet whose only fault is a mis-parametrised edge curve gives a solid
status: done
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
  profile offset inward by d(z) = r − sqrt(r² − (z − 10 + r)²) (corners mitred: see
  Research), so V = area · (10 − r) + ∫ A(−d(z)) dz. Compute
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

Iteration research (2026-12-19):
- Cause: the loose edge's 3D curve and its pcurve on the top plane agree (range is
  right). Its pcurve on the fillet torus is wrong: a `Geom2d_Line` at v = π/2 that runs
  +u from u = 0.8804, where the face's wire needs it to run from u = −0.0489 to 0.8804
  (the reverse end; 42.87 off in 3D). The tolerance 42.87 is that pcurve's deviation.
- Repair (prototyped in OCP 8.0.1, r = 1 and 3): for each face of a loose edge, sample
  the pcurve against the 3D curve; where it is off, project the 3D curve on the surface
  (`GeomProjLib::Curve2d`), shift it by whole periods so its ends meet the UV ends of
  the face's other edges at the shared vertices (the raw projection is one u-period
  off, and the face is then invalid), replace it, reset the edge and vertex tolerances,
  `SameParameter`, `UpdateTolerances`. Result valid, tolerance ≤ 4.2e-7, volume
  unchanged.
- Conditions: the 3D curve must agree with at least one face (the curve is trusted),
  the edge must not be a seam (two pcurves on one face), and the edge and its vertices
  must be new (not shared with the input shape, whose tolerances would change). Else the
  old guard error stays.
- Rejected: `ShapeFix_Edge::FixRemovePCurve`/`FixAddPCurve` (return false, nothing
  done); `BRep_Builder::UpdateVertex` to lower a tolerance (it only raises); a global
  tolerance reset of the whole result (touches shared input sub-shapes).
- Oracle: build123d `offset` fails on this plan (the tangent contact at T). Analytic
  instead: every offset piece is a line or a concentric arc, area by Green's theorem.
  The task's first model (rounded at the reflex corner Q, a rolling-ball blend) gives
  20248.7520 / 19786.5288: 5e-6 / 1.5e-4 off OCCT, growing as r³. A fillet of edges
  only does not round Q: the vertical edge there is not filleted, so the two rim tubes
  end at their intersection (mitred, as at the convex corners). Mitred model:
  20248.6470193551 (r = 1), 19783.4937886429 (r = 3); OCCT raw 20248.6486 / 19783.4935
  (7.9e-8 / 1.5e-8). Script `crates/cad-lang/tests/oracle/fillet_band_boss.py`
  (`--round` prints the rounded variant).
- API: `Kernel::max_tolerance` (the check needs the largest edge/vertex tolerance).

## Result
- `repair_loose_pcurves` in the shim: runs when a fillet result is looser than
  radius / 4. It rebuilds pcurves that disagree with a trusted 3D curve, shifts them by
  whole periods (rejects a UV miss > 1e-5), resets the edge and vertex tolerances, and
  raises them again only on the faces at the repaired vertices. A repair that throws,
  or a loose edge that does not fit, keeps the old guard error and its fallbacks.
- `Kernel::max_tolerance` (bridge `shape_max_tolerance`).
- Reproducer: r = 1 → 20248.6486 (oracle 20248.6470, 7.9e-8), tolerance ≈ 2.8e-7;
  r = 3 → 19783.4935 (oracle 19783.4938, 1.5e-8), tolerance ≈ 4.2e-7. STEP round-trip
  volumes match too.
- Known limits: only a pcurve fault is repaired. A wrong 3D curve, a seam edge, or an
  edge shared with the input stays an error. ModelMania 2003 Phase 1 "ALL FILLETS R3"
  also fails on other edges (plate step, arm/boss junction): not rechecked here.
