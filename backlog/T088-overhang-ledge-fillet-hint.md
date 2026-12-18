---
id: T088
title: Fillet error names a narrow overhang ledge at the end of the edges
status: ready
priority: 3
depends: []
---

## Goal
A tang (a plate extruded from a front sketch) that stands on a turned body overhangs the
round shoulder at its corners: at the tang foot, the tang reaches 1.12 mm past the shoulder rim.
The overhang leaves a small face that faces down (area 2.21, at most 1.12 wide). An R2 fillet of the tang outline
fails: its ends would have to run over that ledge. R1 works, R2 fails, in cadai and in
build123d. Today the error says "fillet the failing ones with a smaller radius". The
drawing needs R2, so the agent is stuck. A way that works: round the tang edges on the
tang before the union (`tang = tang0.fillet(...)`, then `lower + tang`). A shoulder that covers the tang
corners (radius 18) also works. Found in a dry run of ModelMania 2016 Phase 1 (clevis: revolved
R20 body, 12 thick tang with R14 end, all R2 red fillets).

## Acceptance criteria
Reproducer (the last statement fails):
```
outline = hull([circle(20, plane=XZ), circle(14, at=[0, 44], plane=XZ)])
half = outline & rect(30, 46, plane=plane([0, 0, -20], normal=[0, -1, 0]))
lower = revolve(half)
upper = outline & rect(60, 40, plane=plane([-30, 0, 26], normal=[0, -1, 0]))
tang = extrude(upper, 12, symmetric=true)
body = lower + tang
f = body.fillet(body.edges("#Y", min_z=27), 2)
```
- `f` is an error at `fillet`. The message names a narrow face at the end of the failing
  edges: a point with |x| within 0.3 of 16.3, |y| within 0.5 of 4.5, z within 0.1 of 26.
  It also gives the face width as a number between 0.9 and 1.3, and says that it is
  narrower than the radius 2.
- The hint names the statement `tang` and says to round its edges before the union
  (the text contains `tang` and "before").
- The way of the hint works: the reproducer with `tang0 = extrude(upper, 12, symmetric=true)`,
  `tang = tang0.fillet(tang0.edges("#Y", min_z=27), 2)`, `f = lower + tang` is a valid
  solid. Its volume equals the build123d volume (`oracle/measure.py`) within 1e-6 relative.
  (Seen in the dry run: build123d `.volume` 54672.9936; cadai showed 54673.4. Research must explain
  the gap before it fixes the expected value.)
- No false alarm: with `body = lower + cylinder(18, 4).move(0, 0, 22) + tang` (the shoulder
  covers the tang corners), the same R2 fillet works (valid solid).
- No regression: the existing fillet diagnosis checks (sliver, narrow gaps, mixed
  convexity, earlier-round contact) still pass (the gate covers them).

## Research
Filled in phase 2.

## Result
Filled when closing.
