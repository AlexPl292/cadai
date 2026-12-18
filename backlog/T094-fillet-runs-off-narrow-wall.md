---
id: T094
title: Fillet error names a side wall narrower than the radius
status: done
priority: 3
depends: []
---

## Goal
A 14 thick web joins a Ø35 hub 30 high; the web top is at z = 27, 3 below the hub top. The
R4 junction fillet at z = 27 must climb the hub wall by 4, but the wall ends 3 above the
edge (at the hub top rim). R2.99 works, R3 and up fail. Today the error says "fillet the
failing ones with a smaller radius" (or the raw OCCT text for a single edge). The drawing
needs R4, as a fillet that runs over the hub top rim (SOLIDWORKS overflow). A way that works:
make the hub taller than the round needs, fillet, then cut the hub back to its height.
The error should say why the edge fails (the face beside it is narrower than the radius)
and give both ways. Found in a dry run of ModelMania 2008 Phase 1 (hub with web
arms 14 thick, 1 below a 16 high frame that is 2 below the 30 high hub top; red R4 at the
hub junction).

## Acceptance criteria
Reproducer (the last statement fails):
```
hub = cylinder(17.5, 30)
flange = cylinder(40, 14).move(0, 0, 13)
body = hub + flange
f = body.fillet(body.edges(radius=17.5, min_z=26, max_z=28), 4)
```
- `f` is an error at `fillet`. The message names the narrow face beside the edge (the
  word "cylinder" and a point with z between 27 and 30), gives its width as a number within
  0.01 of 3, and says it is narrower than the radius 4.
- The hint names the statement `hub` (the maker of the narrow face), gives a radius below 3
  that works, and says to make that face larger first and cut it back after the fillet
  (contains "cut").
- The way of the hint works: the reproducer with `hub = cylinder(17.5, 34)` and
  `result = f - cylinder(30, 10).move(0, 0, 30)` is a valid solid. Its volume equals the
  analytic value (Pappus: hub + flange cylinders plus the revolved fillet section
  r ∈ [17.5, 21.5], z ∈ [27, 30], outside the circle of radius 4 centred (21.5, 31))
  within 1e-6 relative. Research writes the formula and the number.
- Same diagnosis for a straight arm (several junction edges): `hub = cylinder(17.5, 30)`,
  `arm = box(60, 20, 14).move(0, -10, 13)`, `body = hub + arm`,
  `f = body.fillet(body.edges(radius=17.5, min_z=26, max_z=28), 4)` is an error whose
  message gives the width 3 (within 0.01).
- No false alarm: with `hub = cylinder(17.5, 32)` (wall 5 above the edge) the R4 fillet of
  the reproducer works (valid solid).
- No regression: the existing fillet diagnosis checks (sliver, narrow gaps, end ledges,
  mixed convexity, earlier-round contact, tangent contact) still pass (the gate covers them).

## Research
- Cause: after `hub + flange` the hub wall above the flange is its own cylinder face,
  z 27..30. The R4 round must touch it 4 above the edge; the face ends 3 above (the hub top
  rim). Measured in cadai: R2.99 works, R3 and up fail (also in the 2008 dry run on the
  real web).
- Today: one edge → the raw OCCT text ("did not finish ... try a smaller radius"); several
  edges → "fillet the failing ones with a smaller radius". Neither names the cause.
- Way out verified in cadai: hub 34 high, R4 fillet, cut the part above z = 30 →
  valid, 86157.7.
- Volume of the way out (analytic, Pappus): hub π·17.5²·30 + flange π(40² − 17.5²)·14 +
  2π∫r dA over S = {r ∈ [17.5, 21.5], z ∈ [27, 30], (r − 21.5)² + (z − 31)² ≥ 16}.
  With u = r − 21.5, w = z − 31, s = √(16 − w²): ∫r dA = ∫_{−4}^{−1} [21.5(4 − s) − w²/2] dw
  = 258 − 10.5 − 21.5·(4π − √15/2 − 8·asin(1/4)) = 62.418606647445046.
  V = 86157.66711518321. Midpoint-rule cross-check of ∫r dA (2000²): 62.4182 (agrees to 7e-6).
- Approach: kernel query `side_widths(shape, edges, max)`. For each edge, each face that
  holds it: width = the distance from the edge to the face edges that share no vertex with
  it; report when below `max`. Distinct from `end_ledges` (faces at the end vertex that do
  not hold the edge) and `narrow_gaps` (two selected edges on one face).
  Eval: after the mixed-convexity check and before the generic single-edge / failing-edges
  errors, take the selected edges with a side face narrower than the size; give the error
  only when those edges fail with the size and work with 0.9 × the narrowest width (no
  false alarm). Hint: a radius below the width, or make the maker of the face reach past
  the edge by more than the radius, round, and cut it back.
- Rejected: probing the round's contact line in OCCT (`ChFi3d` internals; not exposed);
  reusing `end_ledges` (it skips faces that hold the edge by design).
- Edge cases: a thin plate with R larger than its thickness (side face narrower than R):
  the same message is right ("use a radius below the width"); a hole near the edge on the
  side face: its rim is a non-touching edge, so the width is its distance (also a real
  cause).

## Result
- Kernel query `side_widths`: per selected edge and face beside it, the smallest distance
  from the points at 1/4, 1/2, 3/4 of the edge to the face edges that share no vertex with
  it, and the place. First version measured from the whole edge; it caught the T088 ledge
  (narrow only at the edge end) → inner points only.
- Fillet error (`narrow_side_wall`, before the generic single-edge / failing-edges errors):
  edges with such a face that fail alone, fail with the radius and work with 0.9 × width.
  Message: face type, width, place; hint: a radius below the width, or make the maker reach
  more than R past the edge, fillet, cut back.
- Reproducer: "cylinder face 3 wide at (0, 17.5, 28.5)", "e.g. 2.7", maker `hub`. Way out
  volume = analytic 86157.66711518321 within 1e-6. Also on the 2008 dry-run web.
- Thin plate with R above its thickness now gets this message (correct cause); its T088
  check (no overhang hint, "fail with radius 2") still passes.
- Spec text: fillet paragraph of `grammar/cad.ebnf`.
- Known limits: a face narrow only between the sample points is missed (falls back to the
  generic error); with several candidates each is filleted alone, and on a `None` return
  the generic path probes them again (slower error path, not wrong).
