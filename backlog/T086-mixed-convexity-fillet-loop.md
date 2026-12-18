---
id: T086
title: Fillet error splits a loop that mixes concave and convex edges
status: ready
priority: 3
depends: []
---

## Goal
A boss (hub) that is wider than the arm it sits on and runs into a cut (a slot arch) has a
junction loop that is partly concave (hub wall meets the arm faces) and partly convex (hub
wall ends at the slot arch). OCCT cannot fillet the whole loop in one go. It can fillet the
concave edges as one selection, and then the convex edges in a second statement. cadai's
error does not say so: with radius 2 it says "keep them in one selection" for a mixed list
of concave and convex edges (that selection fails), and with radius 0.5 it says the hub wall
edges fail "alone and with the selected edges they meet" and hints at a smaller radius
(no radius helps). Found in a dry run of ModelMania 2018 Phase 1 (yoke with a Ø26 hub on
22.7-thick arms, slot cut after the hub).

## Acceptance criteria
Reproducer (all checks use it):
```
u = extrude(rect(48, 40, center=true, plane=XZ).move(0, 0, 20) + circle(24, at=[0, 40], plane=XZ), 22, symmetric=true)
hub = u + cylinder(13, 27).move(0, 0, 40)
cut = hub - extrude(rect(22, 41, center=true, plane=XZ).move(0, 0, 19.5) + circle(11, at=[0, 40], plane=XZ), 40, symmetric=true)
```
- `result = (cut.edges(created_by=hub) - cut.edges(">Z")).fillet(2)` fails at `fillet`. The
  message contains "concave" and "convex". It names the concave edges (the hub/arm splines,
  e.g. "spline (length 26.9149)", and the hub/arm-side lines "line (length 14.4342)") as the
  first statement and the convex hub/arch splines ("spline (length 15.655)") as the second.
  It does not contain "keep them in one selection". The hint contains "concave edges first".
- The same selection with `fillet(0.5)` gives the same split (contains "concave", "convex",
  "concave edges first"), and the hint does not contain "smaller radius".
- Following the hint works: `a = (cut.edges(created_by=hub) - cut.edges(">Z") - cut.edges(created_by=cut)).fillet(2)`
  then `result = (a.edges(type="spline", created_by=cut) & a.edges(created_by=hub)).fillet(2)`
  gives a valid solid with volume 40991.26419830257 ± 1e-6 relative (oracle: build123d, the
  same two stages; the one-statement fillet of all 9 loop edges fails there too).
- No false alarm: a selection of only concave or only convex edges keeps its existing message
  (existing fillet-diagnosis checks stay green).

## Research

## Result
