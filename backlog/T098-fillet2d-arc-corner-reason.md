---
id: T098
title: fillet2d error at a line-arc corner gives the real limit
status: ready
priority: 5
depends: []
---

## Goal
`fillet2d` at a corner between a line and a convex arc fails when no circle of the radius
can touch both, even when both edges are long. The error says "an edge next to it is too
short for the radius", which is false and does not tell the agent which radius fits
(ModelMania 2006 dry run: R20 nose of a knob arm, both edges longer than 70).

## Acceptance criteria
Reproducer (arc circle through the three points: centre (6.4, −52.25), R = sqrt(6.4² + 84.25²)
= 84.4926..., computed from the points; bottom edge 92 long, arc about 70 long):
```
front = polyline([[-60, 0], arc([-30, 24], [0, 32]), [32, 0], [-60, 0]], plane=XZ).fillet2d(20, at=[-60, 0])
```
- The error at `fillet2d` does not say "too short" and names the largest radius that fits
  at that corner: a circle of radius r tangent to the line z = 0 (above it) and inside the
  arc circle needs r + 52.25 ≤ R − r, so r_max = (R − 52.25) / 2 = 16.121... (given to at
  least 2 decimals, value from this formula, not from cadai).
- A check uses a radius just below r_max (e.g. r_max − 0.05) and gets a valid profile.
- The existing "too short" message stays for a corner between two lines where an edge is
  too short (e.g. rect(10, 2).fillet2d(1.5)).

## Research
Filled in phase 2.

## Result
Filled when closing.
