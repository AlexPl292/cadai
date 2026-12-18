---
id: T102
title: Shell opens a face that joins its neighbours smoothly
status: ready
priority: 2
depends: []
---

## Goal
`shell` fails at every thickness when an open face joins a kept face along a smooth
(tangent) edge: a rounded box opened at a side, a box with rounded top edges opened at the
top, a cylinder with a rounded top opened at the top. Other CAD systems shell these (the
rim follows the round). This is a common modelling step (enclosures, cups, knobs). Today
the agent gets an error and must cut the cavity by hand.

Probes (OCCT 7.9.3, `BRepOffsetAPI_MakeThickSolid`, join Arc): rounded box R4 opened at
`<Y`, t = 1, 2, 3.9, 4 fail ("not one hollow solid"); R4.5 t 4 fails; box with all edges R5
opened at `>Z` t 2 fails (invalid); cylinder R10 × 20 with a R3 top round opened at `>Z`
t 1 fails (invalid).

## Acceptance criteria
Reproducers, each a valid solid with the analytic volume (within 1e-6 relative):
```
b = extrude(rect(60, 40, center=true).fillet2d(5), 20)
result = b.shell(b.faces("<Y"), 2)
```
Rounds R5 > t: the cavity is the inward offset (inner corners R3), open through y = −20.
Derive the volume in Research (outer 20·(2400 − (4 − π)·25) minus the cavity: offset
profile 56 × 36 with R3 corners, its −Y part extended to y = −20, × height 16).
```
b = extrude(rect(60, 40, center=true).fillet2d(4), 20)
result = b.shell(b.faces("<Y"), 4)
```
Rounds R4 = t: V = 20·(2400 − (4 − π)·16) − 52·36·12 = 25261.3096 (the T099 way-out).
```
c = cylinder(10, 20)
d = c.fillet(c.edges(">Z"), 3)
result = d.shell(d.faces(">Z"), 1)
```
Derive the volume in Research (Pappus for the round and its offset R2).
- Negative: a shell that still fails names the smooth edge (T099 message), not "too large".
- No regression: the T097 and T099 checks stay green.

## Research
Filled in phase 2. Ideas: shell = part − cavity, cavity = inward offset of the closed
solid (no open face) united with a prism of its open-face image run out through the open
side; or split the open face off at its smooth edges first.

## Result
Filled when closing.
