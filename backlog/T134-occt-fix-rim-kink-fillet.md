---
id: T134
title: Patch OCCT ChFi3d for the rim fillet across an arc end (T125)
status: done
priority: 4
depends: [T133]
---

## Goal
T125 is blocked: a pocket rim fillet that crosses the end of an arc face fails inside OCCT's
ChFi3d corner computation, where two stripes of one closed rim meet at a 7–15° convex kink.
T125's Result lists the next steps. With the local OCCT patch queue (T133), find and fix the
bug in OCCT itself.

## Acceptance criteria
- Reopen T125's checks (they are in T125's test commit; restore if removed) and make them pass
  with the patched OCCT. The patch lives in `third_party/occt/7.9.3/patches/` with a header
  that explains the bug and the fix. Note (T146): T125 has no test commit (it was blocked in
  research), so write its checks from its acceptance criteria. OCCT 8.0.2 shows the same
  fault, so the patch is needed there too if the default ever moves to 8.0.x.
- Debug path first: build with OCCT debug output for `ChFi3d_Builder::PerformIntersectionAtEnd`
  / `PerformOneCorner` and record where the wrong solution is chosen (Research).
- No regression: every fillet/chamfer check and all golden evals stay green with the patched
  build; the build123d oracle (unpatched OCCT) still gives the expected values.
- If the fix is not found within the fix budget, mark blocked with what was learned (rule 6);
  do not split again (rule 8).
- With the Homebrew OCCT the T125 checks may still fail: gate them on the patched build, and
  write that in the task Result.

## Research
Debug path: a C++ reproducer (`BRepFilletAPI_MakeFillet` on cadai's STEP of `p`, r = 2,
same edge sets) against the local build, with `getenv`-gated prints in ChFi3d. Every rim
corner is a two-stripe corner (`ChFi3d_FilBuilder::PerformTwoCorner`), not
`PerformIntersectionAtEnd`/`PerformOneCorner`: kink corners (24, ±6, 40) take the bevel path
(`PerformTwoCornerbyInter`), top corners (23.47, ±6, 45) the knee path that also calls it.
Two defects, both about periodic 2D parameters:
1. Kink corners, side where the arc ends. `ChFi3d_IntTraces` intersects the two stripe traces
   on the common face (pocket wall): a line and a full circle (periodic), so 2 roots, the
   true one next to the vertex, a second one 5.5 away. With a periodic trace it keeps the
   root whose (shifted) parameter is nearest to the stripe end parameter `pref2`; the true
   root is at 0.618 from it, the wrong one (6.033 → −0.250 after one period) at 0.363. On
   the other side the roots come in the other order and the 2D-distance fallback picks the
   true one. Wrong root → the cylinder/torus intersection runs 5.4 down the wall → the loose
   edge of T125. Fix: with `Check2dDistance` (set only by the two-corner callers) take the
   root nearest to the common vertex.
2. Top corners, the other side. `PerformTwoCornerbyInter` (knee) clamps the window
   `[wi − δ, wi + δ]` on the small stripe's trace to the pcurve bounds `[0, 2π]`; `wi =
   −0.023` lies just before the seam → empty window → it gives up and `PerformTwoCorner`
   builds a fill patch (2 BSpline faces). The −x side gets the exact miter. The two sides
   differ by 7.8e-6 relative (the T125/T127 oracle asymmetry). Fix: do not clamp on a
   periodic pcurve.
- Results (reproducer, stock → patched): 7° +x 49496.4262 / −x tol 5.11 → both
  49496.04041287, tol 2.8e-7; 10° −x invalid (tol 17.3) → valid, symmetric; 0° sides
  differed by 0.39 mm³ (fill patch) → symmetric.
- Not fixed, same in stock and patched: 2° and 4° tolerance 0.073 / 0.147 on both sides;
  15° `NOT DONE` on both sides. Follow-up task.
- Expected values: T125's planned one-rim value 49496.42624490228 is the oracle's +x rim,
  which took the fill-patch fallback (defect 2), so it is not the rolling-ball fillet. With
  the arc written the other way, stock OCP 8.0.1 takes the exact path at all 4 corners of
  the −x rim (valid, tol 1.2e-7, faces only planes/cylinders/tori): 49496.04041285896. That
  is the provenance of the checks. A stitch of the two stock sides along z = const failed:
  the boolean on the loose −x result returns an empty solid.
- Rejected: changing `recadre` to the nearest period copy (the wrong root stays nearer to
  `pref2` in any period); 2D distance for all callers (the other callers pass no vertex).
- T127's two error checks assert the 7° failure; with the patch the rim rounds, so they hold
  only on stock OCCT.

## Result
Done. `third_party/occt/patches/0002-chfi3d-two-corner-periodic-traces.patch` fixes both
defects (see Research). With the patched build:
- T125 rim, 7°: one rim 49496.0404128 on either side, both rims 49415.2760827, largest
  tolerance 2.8e-7, both arc directions. The oracle exact-path value agrees to 4e-14.
- Also fixed: 10° (stock −x invalid, tol 17.3) and the 0° side asymmetry (fill patch).
- Gate green on the patched build and on Homebrew's, 31/31 evals each.
Known limits:
- The checks (`crates/cad-lang/tests/rim_arc_end_fillet.rs`) run only on the patched build
  and skip on Homebrew's OCCT, the build the autopilot gates use. With Homebrew's OCCT the
  7° rim still fails with T127's kink diagnosis, and T127's error checks still hold there.
- T125's planned one-rim value (49496.426) came from a fill-patch fallback. The checks use
  the exact rolling-ball value.
- 2°, 4° (loose tolerance) and 15° (no result) still fail: follow-up T159.
