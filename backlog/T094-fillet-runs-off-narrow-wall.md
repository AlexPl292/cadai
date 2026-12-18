---
id: T094
title: Fillet error names a side wall narrower than the radius
status: ready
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

## Result
