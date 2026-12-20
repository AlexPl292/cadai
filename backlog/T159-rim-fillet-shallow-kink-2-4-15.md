---
id: T159
title: Rim fillet across a 2°, 4° or 15° kink (loose edge, no result)
status: in-progress
priority: 4
depends: [T134]
touches: [occt]
---

## Goal
T134 patched OCCT's ChFi3d two-stripe corners (patch 0002): the T125 pocket rim now rounds
at a 0°, 7° and 10° kink, valid and mirror-symmetric. The same reproducer still fails at
other kink angles, on stock and patched OCCT alike (C++ reproducer of T134,
`BRepFilletAPI_MakeFillet`, r = 2, one rim of 6 edges):
- 2°: valid, largest tolerance 0.0733 on both sides; the sides differ by 1.1 mm³.
- 4°: valid, largest tolerance 0.1466 on both sides; the sides differ by 2.2 mm³.
- 15°: `IsDone` false on both sides.
Find the cause in ChFi3d with the T134 debug path (getenv-gated prints in a scratch copy of
`third_party/occt/src`) and fix it in a new patch of the queue.

## Acceptance criteria
- The T125 reproducer (`model(taper, rounded)` in `crates/cad-lang/tests/rim_kink_fillet.rs`;
  `rim_arc_end_fillet.rs` has the 7° model) at 2°, 4° and 15° gives a valid solid with largest tolerance ≤ 1e-3 for one rim
  and for both rims, on the patched build.
- Volumes within 1e-6 relative of the oracle (OCP 8.0.1 on cadai's STEP of `p`, on a side
  where stock OCCT takes the exact path, or another independent source); if the oracle has
  no exact side for an angle, write that in Research and use mirror symmetry plus the
  validity checks.
- On the patched build no check covers T127's kink diagnosis (its 7° error checks skip
  there). While 15° still fails on the patched build, add a 15° check of the diagnosis
  that runs there.
- No regression on the patched build: `CADAI_OCCT=local scripts/gate.sh` green.
- If the fix is not found within the fix budget: blocked with what was learned.

## Research
Debug path as in T134: C++ reproducer (`BRepFilletAPI_MakeFillet`, r = 2, the 6 rim edges of
one side, on cadai's STEP of `p`) against the local build, with `getenv`-gated prints in
ChFi3d. Two causes for 2° and 4°, both outside the corner code that T134 fixed:
1. `ChFi3d::IsTangentFaces` calls a face pair G1 when the normals differ by up to 0.1 rad
   (5.7°, the `EpsG1` argument of `LocalAnalysis_SurfaceContinuity`). So the kink edge at
   2° and 4° counts as smooth: `PerformElement` puts the taper rim edge and the arc rim edge
   in one spine, and the stripe walks across the kink. No corner is built; the stripe jumps
   by about r·angle (tolerance 0.0733 at 2°, 0.1466 at 4°). Fix: a tolerance argument,
   default 0.01 rad (the fillet builder's default angular tolerance). `BRepOffset_Analyse`
   passes 0.1 and keeps its behaviour.
2. With 1 fixed, the corners are two-stripe bevels (`PerformTwoCornerbyInter`, sameparam
   branch). On the side where the arc ends, the end of the cylinder × torus intersection lies
   at torus U = 0, inside the trimmed U range [−0.99, 3.52]. `GeomInt_IntSS` maps points with
   `ElSLib`, which gives U in [0, 2π): points just before the seam map to ≈ 6.28, out of the
   range, and the line stops 0.0031 short. `ChFi3d_ComputeCurves` shifts the pcurves onto the
   known ends, and the gap becomes the edge tolerance (4.7e-3). Fix: `trsfsurf` rotates an
   elementary surface about its axis so that its trimmed U range lies in (0, 2π); the pcurves
   are shifted back. On the other side the end is at U = 0.21, so no change there.
- Results with both fixes (reproducer, one rim, −x / +x): 2° 51888.8850874455 /
  51888.8850874794, 4° 50935.6276337011 / 50935.6276337401; largest tolerance 2.8e-7 on all.
  Scan 0.7°–10° in steps: all valid, tolerance ≤ 8.3e-7, sides within 1.1e-9 relative. 7°
  unchanged (49496.04041285, the T134 oracle value). 0.3° and 0.5° are below 0.01 rad and stay
  as before (one stripe, tolerance 0.011 / 0.018).
- Rejected: a vertex-only check in `FaceTangency` (the stripes still walked across the kink
  edge, so the corner had no point on the pivot: fill patch, tolerance 3e-3); a walking
  fallback in `ComputeCurves` for a short GeomInt line (exact at 2°, invalid at 4°).
- 15° is not a ChFi3d defect: the pocket floor (z = 20) is too narrow for r = 2. At 15° the
  taper meets z = 20 at x = −(xb + (24 − xb)/2) = −18.641, the pocket's back wall is at
  x = −18, so the floor is 0.641 wide. Floor and taper meet at 75° (taper 15° off vertical),
  so a ball of radius r touches the floor r / tan(37.5°) from the edge: 2.607 for r = 2. It
  would touch the floor inside the back wall, and the back wall faces −x like the taper, so no
  rolling ball fits there. Largest radius: 0.641 · tan(37.5°) = 0.492 (cadai reports R≈0.48).
  Same at 12° (floor 1.752, needs 2.470). With a wider floor (inner rect 24 instead of 36) the
  15° rim rounds at r = 2, one rim and both. So no OCCT patch can meet the 15° criterion for
  this model. cadai's diagnosis of it names the 15° kink as the cause and hints at a
  `fillet2d(5)` of the kink, which does not widen the floor: follow-up task.
- Oracle: stock OCP 8.0.1 on the STEP of `p` (same edge set) has no exact side at 2° or 4°:
  −x 51889.30221799896 / +x 51887.82067001885 at 2°, 50936.07451709233 / 50933.49612519459 at
  4°, tolerance 0.0733 / 0.1466 on both sides (cause 1). So the checks use mirror symmetry
  (−x rim = +x rim within 1e-6), the independence of the two rims (both = p − 2 × (p − one))
  and validity with largest tolerance ≤ 1e-3.

## Result
(empty)
