---
id: T061
title: Spline segments in profiles
status: done
priority: 4
depends: []
---

## Goal
Profiles today have only straight lines, three-point arcs and circles. Free-form outlines
cannot be drawn: the speaker wall mount (`bench/tasks/speaker-wall-mount`) asks for an embossed
heart on the side walls, and many ModelMania parts have smooth transitions. build123d has
`Spline(points, tangents=...)`; CadQuery has `spline()`. An agent needs a smooth curve through
points inside a `polyline` profile.

## Acceptance criteria
- A `polyline` item `spline(points, tangents=none)` draws an interpolating B-spline from the
  previous point through the given points (the last one is the end point). Optional
  `tangents=[start, end]` (2D directions) fix the end tangents.
- Checks (provenance next to the values):
  - collinear points give a straight segment: a rectangle whose one side is a spline through
    collinear points has the analytic area.
  - a closed outline with a spline is a valid face; its area matches build123d `Spline` with
    the same points and tangents (oracle value in the test).
  - with `tangents`, the edge tangent at the start equals the given direction (within 1e-6).
- The profile works with `extrude`, `pad`, `pocket`; edges select as `spline`.
- Golden eval part from the oracle (build123d): a plate with an embossed spline outline.
- Negative checks with line/col and a hint: fewer than one point; a point equal to the
  previous point; a spline outline that crosses itself (invalid face).
- `cad spec` and the modeling skill mention it.

## Research
- Approach: kernel `Segment::Spline { through, to, tangents }` built with
  `GeomAPI_Interpolate(points, periodic=false, tol=1e-6)` and, with tangents,
  `Load(t0, t1, scale=true)` (two points: the per-point `Load`), exactly as build123d
  `Edge.make_spline` does for `Spline(..., tangents=...)` (it normalizes the tangents first).
  Language: `spline(points, tangents=)` returns a polyline item like `arc(...)`; `path()`
  checks repeated points with the item positions.
- Tangent check: no kernel query gave edge tangents, so a new `Kernel::edge_ends` returns
  the point and unit tangent at both ends of an edge (curve parameter direction).
- Rejected: Bezier / control-point splines (agents and the task speak of points on the curve);
  periodic splines (a polyline item has a previous point; a closed outline ends at its start).
- Edge cases: empty list; one point (straight piece); a point equal to the previous point
  (OCCT interpolation fails); collinear points (straight B-spline); zero or wrong number of
  tangents; spline in `polygon`; path starting with a spline; self-crossing outline
  (`BRepCheck_Wire::SelfIntersect` in `face_of`).
- Oracle values (build123d, `oracle/` env):
  ```python
  with BuildSketch() as s:
      with BuildLine():
          Line((0, 0), (20, 0))
          Spline((20, 0), (25, 8), (18, 16), (0, 12), tangents=((1, 0), (-1, 0)))
          Line((0, 12), (0, 0))
      make_face()
  g = GProp_GProps(); BRepGProp.SurfaceProperties_s(s.sketch.faces()[0].wrapped, g, 1e-9)
  g.Mass()  # 316.2288773427338; without tangents 388.18811870490316
  # Spline((20, 0), (0, 12), tangents=((0, 1), (-1, 0))) instead: 205.33333333333331
  ```
  The default `s.sketch.area` (316.2357) is off by 2e-4: OCCT's fixed-order integration is
  imprecise on B-spline boundaries. The eps value is converged and equals Green's theorem.
- OCCT versions: the oracle runs OCCT 8.0.1 (OCP), cadai 7.9.3. `GeomAPI_Interpolate` and
  its `ScaleTangents` are the same code in both; the curves agree (end derivative lengths
  1.98169 and 3.99931).
- Golden part `spline_emboss_plate`: plate 60 × 40 × 5 with a padded spline outline,
  V = 14536.765632 (Gauss-Kronrod; exact 12000 + 3 · 845.588544).

## Result
- Built: `spline(points, tangents=)` [bspline, interp_spline] as a `polyline` item;
  `Segment::Spline` in the kernel (`GeomAPI_Interpolate`, build123d `Edge.make_spline`
  semantics: tolerance 1e-6, normalized tangents scaled to the curve); `Kernel::edge_ends`.
- Volume metrics (cadai and `oracle/measure.py`) now use `VolumePropertiesGK` (eps 1e-9). The
  default integration was off by 7e-5 on the golden part. Analytic parts unchanged.
- Checks: 11 language + 1 CLI + golden part `spline_emboss_plate`; all failed first on the
  `todo!()` stub. Two `test-fix` commits: ae07ab3 (edge locator used the bbox, which includes
  the 1e-7 edge tolerance), 9855790 (oracle values from imprecise integration; proof in the
  journal).
- Review: 3 minor findings, all confirmed. A misplaced doc comment (fixed); the self-crossing
  error gave only "reorder the points" for splines (now a spline hint, message text only);
  the test-fix proofs belong in the journal (done).
- Limits: surface area of spline and extrusion faces stays imprecise (~1e-3 on one face;
  follow-up T064). No periodic or control-point splines.
