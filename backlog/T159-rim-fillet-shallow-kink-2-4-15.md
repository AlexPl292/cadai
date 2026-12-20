---
id: T159
title: Rim fillet across a 2°, 4° or 15° kink (loose edge, no result)
status: done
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
   default 0.025 rad (1.4°). `BRepOffset_Analyse` passes 0.1 and keeps its behaviour.
   0.01 rad (the builder's angular tolerance) was too strict: the approximated boss/web
   fillet faces of T096's part are tangent to the web only within 0.0121 rad.
2. With 1 fixed, the corners are two-stripe bevels (`PerformTwoCornerbyInter`, sameparam
   branch). On the side where the arc ends, the end of the cylinder × torus intersection lies
   at torus U = 0, inside the trimmed U range [−0.99, 3.52]. `GeomInt_IntSS` maps points with
   `ElSLib`, which gives U in [0, 2π): points just before the seam map to ≈ 6.28, out of the
   range, and the line stops 0.0031 short. `ChFi3d_ComputeCurves` shifts the pcurves onto the
   known ends, and the gap becomes the edge tolerance (4.7e-3). Fix: only when the GeomInt
   line stops short of a known end (farther than the input points allow), GeomInt runs
   again with each elementary surface whose trimmed U range holds the seam rotated about its
   axis so that the range lies in (0, 2π) (`trsfsurf`); the pcurves are shifted back and the
   better line is kept. On the other side the end is at U = 0.21: no retry there.
- Results with both fixes (reproducer, one rim, −x / +x): 2° 51888.8850874455 /
  51888.8850874729, 4° 50935.6276337011 / 50935.6276337676; largest tolerance 2.8e-7 on all.
  Scan 1.5°–10°: all valid, tolerance ≤ 5.4e-7, sides within 1.5e-12 relative. 7° is
  bit-identical to the build without the patch (49496.0404128581 / 8713). 0.5° and 1° are
  under 0.025 rad and stay as before (one stripe, tolerance 0.018 / 0.037).
- Rejected: a vertex-only check in `FaceTangency` (the stripes still walked across the kink
  edge, so the corner had no point on the pivot: fill patch, tolerance 3e-3); a walking
  fallback in `ComputeCurves` for a short GeomInt line (exact at 2°, invalid at 4°); the seam
  rotation on every GeomInt call: it changed T096's boss/web fillet slightly (corner curve
  tolerance 1e-7 → 5.9e-7), and the later per-edge probes of T096's sliver diagnosis then
  failed (`hint_fresh_name.rs`, 2 checks red in the first gate run).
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
Done for 2° and 4°; the 15° part of the first criterion is infeasible for this model (proof
below), so it is not met. `third_party/occt/7.9.3/patches/0003-chfi3d-shallow-kink-corners.patch`
fixes both causes (see Research). With the patched build:
- 2° and 4°: one rim and both rims valid, largest tolerance 2.8e-7, both arc directions;
  −x and +x rims agree to about 1e-12 relative; both rims = the two single rims within 1e-6.
  No oracle value: stock OCP 8.0.1 has no exact side at these angles.
- Kinks 1.5°–10° all round exactly; 7° is bit-identical to the build without the patch.
- Side effect, checked: T077's plate meeting an r = 25 boss at 5.1° now rounds (valid,
  tolerance 1.2e-7). Its stock error check skips on the patched build (test-fix 4ac5921);
  review check 9fde350 asserts the round there.
- Gate green with `CADAI_OCCT=local` and on Homebrew's OCCT, 31/31 evals each.
15°: not met, and no OCCT patch can meet it. The pocket floor is 0.641 wide, an r = 2 round
across its 75° edge needs 2.607 of it; the largest radius is 0.4918. A wider floor rounds
at 15° with r = 2. The check `rim_across_a_15_degree_kink_gives_the_largest_radius` asserts
the error with R ≤ 0.4918 on every build. cadai's error blames the kink and hints at a kink
round that does not help: follow-up T170.
Known limits:
- Kinks under 0.025 rad (1.4°) keep the stock behaviour: one stripe, a loose edge of about
  r·angle (0.037 at 1°, r = 2).
- The checks of the fix run only on the patched build; the autopilot gates use Homebrew's
  OCCT and skip them (README note).
- `third_party/occt/README.md` also lost a leftover merge-conflict marker line from T134's
  rebase.
