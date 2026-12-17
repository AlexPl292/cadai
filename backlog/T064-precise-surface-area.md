---
id: T064
title: Precise surface area on non-analytic faces
status: done
priority: 7
depends: []
---

## Goal
`metrics.area` (cadai) and `area` (`oracle/measure.py`) use OCCT's default fixed-order
surface integration. On faces bounded by B-splines and on extrusion faces it is off by up to
~1e-3. Found in T061: the lateral face of a spline emboss 3 high, whose spline is 97.004597
long (`GCPnts_AbscissaPoint`), has the exact area 291.0138; the default integration gives
290.6003, and `SurfaceProperties` with eps gives 297.98 / 307.72 / 283.79 at eps
1e-6 / 1e-9 / 1e-12 (no convergence). The golden part `spline_emboss_plate` passes only
because cadai and the oracle share the same imprecise integration (area 6150.6003, exact
6151.0138). Volume is already precise (Gauss-Kronrod, T061).

## Acceptance criteria
- `metrics.area` of a solid with spline faces is within 1e-7 relative of the exact value.
  Checks (provenance next to the values): `spline_emboss_plate` area = 5860 + 3 · L
  (L = spline length by `GCPnts_AbscissaPoint` at 1e-12), a planar spline face area equals
  Green's theorem.
- `oracle/measure.py` reports the same precise area; its pytest stays green; the golden
  `spline_emboss_plate` expected area is regenerated (a `test-fix` with the proof).
- Analytic parts keep their values (all evals green, no other expected value changes).
- Metrics of the 22 golden parts take no more than 2× the current time.

## Research
Cause: `BRepGProp_Sinert` integrates by Green's theorem in UV, ∮ F(u,v) dv with
F(u,v) = ∫ g(s,v) ds, g = |S_u × S_v|. The inner integral uses one fixed-order Gauss rule
over the whole u range and splits at knots only for B-spline/Bézier surfaces. On an
extrusion of a B-spline (Geom_SurfaceOfLinearExtrusion, u = curve parameter) g = |C'(u)|·h
is piecewise smooth across the curve knots, so the rule does not converge. The eps
variant also does not converge (262.01 / 297.98 / 307.72 at eps 1e-4 / 1e-6 / 1e-9). After
`BRepBuilderAPI_NurbsConvert` it gets closer but still only 291.0131 at eps 1e-12
(exact 291.0138).

Chosen approach (same algorithm in `shim.cpp` and `oracle/measure.py`):
- Per face (oriented FORWARD): area = |Σ_edges ∫ F(u(t), v(t))·v'(t) dt| over the edge
  pcurves (`BRepAdaptor_Curve2d`; reversed edge → minus), F from u_ref = UV-bounds umin.
- Adaptive Gauss-Kronrod 7-15, relative tolerance 1e-12 of ∫|f|, split at the C2
  intervals of the pcurve (outer) and of the surface in u (inner; periodic surfaces:
  breaks repeated by the period).
- Plane, cylinder, cone, sphere, torus, surface of revolution: g does not depend on u, so
  F = (u − u_ref)·g(u, v) (no inner integral).
- v-constant pcurve lines (dv ≡ 0) are skipped.
- Prototype in the oracle env: lateral emboss face 291.013791031542 = 3·L exactly
  (L = 97.004597010514); planar spline face 845.5885441393332 (= Green, = eps-converged
  OCCT); whole part 6151.013791032 in 12 ms. All other 23 golden parts unchanged (≤ 3e-16
  relative; `rounded_block` +1.0e-8, inside the eval tolerance 1e-6).

Rejected:
- `SurfaceProperties` with eps: does not converge on extrusion faces (numbers above).
- NurbsConvert + eps: 2e-6 off at eps 1e-12, slow.
- Triangulation area: mesh error ~ deflection, far from 1e-7.
- `math_KronrodSingleIntegration`: no Python equivalent with the same rules; an own 7-15
  rule keeps cadai and the oracle on one algorithm.

Edge cases: seam edges (two pcurves, chosen by edge orientation), degenerate edges at a
pole (dv = 0), holes (same loop orientation, so they subtract), reversed faces (abs).
Baseline time: `cad-evals` debug binary, 24 parts, 0.54 s wall (median of 5).

## Result
- Built: `precise_area` in `shim.cpp` (used by `metrics`) and in `oracle/measure.py`, the
  algorithm from Research. INTERNAL/EXTERNAL edges are skipped (review finding).
- `spline_emboss_plate` area 6151.0137910315 (exact 5860 + 3·L; was 6150.6003, 6.7e-5 off).
  Planar spline face = Green's value to < 1e-7. Analytic parts: same value to ≤ 4e-16;
  `rounded_block` moves +1.0e-8 to the analytic 622·π (expected value kept, inside 1e-6).
- Time: `cad-evals` debug, 24 parts, 0.54 s before and after (median of 5).
- Checks: `crates/cad-lang/tests/precise_area.rs` (3), oracle pytest (3 new).
- Known limits: `describe_face` size, `face_area` (profile checks) and `face_label` still use
  OCCT's fixed-order `SurfaceProperties` (only for labels and > 0 tests). The
  internal-edge case has only an oracle check: no cadai input reaches such a face (STEP
  import drops INTERNAL edges; a hand-built one fails BRepCheck).
