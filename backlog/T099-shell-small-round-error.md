---
id: T099
title: Shell error names a convex round not larger than the wall
status: ready
priority: 4
depends: []
---

## Goal
A shell fails when the inward offset of a convex round (cylinder, torus tube, sphere with
the material inside) of radius r ≤ t collapses. The kernel shell then removes such rounds,
shells the sharp part and rounds it again. When that fallback also fails, the agent gets
"the thickness is likely too large", which is false. Two cases found in review:
- The open face is next to the R t rounds, so the rim is only t wide and the round R t
  cannot be made again.
- A convex cylinder that is not a fillet (a pin or boss of radius ≤ t) cannot be removed by
  defeaturing.

## Acceptance criteria
Reproducers:
```
b = extrude(rect(60, 40, center=true).fillet2d(4), 20)
result = b.shell(b.faces("<Y"), 4)
```
```
b = extrude(rect(60, 40, center=true).fillet2d(5), 20)
p = cylinder(2, 10).move(0, 0, 20)
u = b + p
result = u.shell(u.faces("<Z"), 4)
```
- Each `result` is an error (or a valid solid whose volume matches an analytic formula
  written in the check). An error names the round face (radius and place) and says that
  its radius is not larger than the thickness, and does not say "too large".
- The hint gives a way that works; a check follows it and gets a valid solid whose volume
  equals an analytic formula derived in Research.
- Negative: `extrude(rect(60, 40, center=true).fillet2d(4), 20)` shelled with thickness 25
  keeps the "too large" message (the walls really meet).

## Research
Filled in phase 2.

## Result
Filled when closing.
