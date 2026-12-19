---
id: T127
title: A closed rim fillet that fails at a shallow kink names the kink and the way out
status: in-progress
priority: 2
depends: []
---

## Goal
OCCT (7.9.3 and 8.0.1) cannot round a closed pocket rim where the rim crosses a shallow
convex kink of the part's outer surface: a tapered plane that meets an arc face at
7–15°. The result has an edge with a tolerance of about 5 (the stripes of the round
meet at the wrong place), and cadai rejects it. The engine fix is blocked
(see T125). Today the error lists the two arc edges as "fail with radius 2" and hints to
leave them out. That hint is wrong: the rim is a closed loop, and an open part of it
fails too. Every smaller radius fails too. The way out that works is to round the kink
before the pocket (a 2D fillet of the profile corner). The error must say so.

Reproducer (mirror-symmetric in x):

```
xb = 24 - 40 * tan(7)
outer = polyline([[-xb, 0], [xb, 0], [24, 40], arc([0, 64], [-24, 40]), [-xb, 0]], plane=XZ)
body = extrude(outer, 20, symmetric=true)
pocket = extrude(rect(80, 60, center=true, plane=XZ).move(0, 0, 40) - rect(36, 80, center=true, plane=XZ).move(0, 0, 40), 12, symmetric=true) & box(80, 12, 25).move(-40, -6, 20)
p = body - pocket
rim = p.edges(created_by=pocket) & p.edges(convex=true)
result = rim.fillet(2)
```

## Acceptance criteria
- The reproducer is an error at the `fillet` call. The message says that the rim
  crosses a corner where two faces of the part meet at a small angle (it gives the
  angle, about 7°, and the point (−24, ±6, 40) or the edge there). It also says that the
  rounds of the rim cannot meet at that corner. The hint says to round that corner
  first: in the 2D profile (`fillet2d(..., at=[...])` with the corner's plane
  coordinates) or with a `fillet` of the kink edge before the pocket. It does not
  advise to leave edges out or to use a smaller radius.
- The same profile with `outer.fillet2d(5, at=[[24, 40], [-24, 40]])` gives a valid
  solid. Its volume is within 1e-4 relative of 49415.62642962391 (oracle OCP 8.0.1 on
  cadai's STEP export of `p` for that profile, build123d `fillet` of the 16 rim edges,
  `BRepGProp::VolumeProperties` eps 1e-9; largest tolerance 1e-4). The tolerance is
  1e-4 because the oracle's two mirror sides differ by 7.8e-6 relative.
- No false alarm: the same reproducer with `tan(25)` (kink 25°, rounds fine today)
  still gives a valid solid; with `tan(0)` (no kink) too.
- Every existing fillet diagnosis check stays green.

## Research
Filled in phase 2. Start from the T125 research (loose BSpline edges between the
fillet's cylinder and torus at the kink vertices; fails at 7°, 10°, 15°).
