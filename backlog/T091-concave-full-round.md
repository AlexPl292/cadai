---
id: T091
title: Full round of a slot or window end (concave)
status: ready
priority: 3
depends: []
---

## Goal
Drawings put "FULL ROUND" on the ends of slots and windows: the flat end face between the
slot's top and bottom faces becomes a half round of radius w/2 tangent to both (SOLIDWORKS
full round fillet on a concave face set; ModelMania 2015 drawing "MODEL MANIA 2014",
"6X FULL ROUND" on the window ends of Phase 1, "4X FULL ROUND" in Phase 2). `full_round`
rounds only rib tops: on a slot end it says "its parallel side faces face each other (a slot
or pocket wall, not a rib)". The only way out today is to build the round end by hand
(offset prism + cylinders + intersection), which needs trigonometry for every end. Found in
the Plan of 2026-12-18 (dry run of ModelMania 2015 Phase 1).

## Acceptance criteria
- `full_round(part, face)` accepts a planar face whose two side neighbours are parallel planes
  facing each other (a slot end): it adds material so that the face becomes a half round of
  radius w/2 (w = distance of the side planes) tangent to both sides and to the face middle.
  The round face gets the statement name as tag. The result passes `BRepCheck`.
- Block with a through slot: `b = box(40, 20, 10) - box(20, 20, 4).move(10, 0, 3)`, then
  `b.face("#X", min_x=9, max_x=11, min_z=3, max_z=7).full_round()` (the end at x = 10):
  volume = 8000 − 1600 + 20·(4·2 − π·2²/2) = 6560 − 40π (analytic: the added region per unit
  length is the 4 × 2 rectangle minus the half disk of radius 2), within 1e-9 relative; one
  new cylinder face of radius 2; bbox unchanged (0..40, 0..20, 0..10).
- Both ends of that slot (two statements) give 8000 − 1600 + 2·(160 − 40π) = 6720 − 80π
  within 1e-9 relative.
- A pocket end whose two side walls are not parallel (a tapered pocket from the top, e.g. a
  trapezoid profile) gives an error that names the face and says what is needed; not a panic
  and not a wrong solid.
- The rib case of the existing `full_round` checks stays green (no check changed).
- Spec text (`cad spec`) and the modelling skill mention the slot-end use with a short example.
