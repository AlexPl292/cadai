---
id: T064
title: Precise surface area on non-analytic faces
status: ready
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

## Result
