---
id: T058
title: Profile booleans and 2D corner fillets
status: ready
priority: 4
depends: []
---

## Goal
ModelMania outlines are made of circles, bars and slots joined with tangent arcs: 2010 Phase 1
(a Y shape with R20 and R10 corner arcs), 2013 Phase 1 (circles joined by bars), 2011 (two
Ø40 circles joined by a waist). In a SOLIDWORKS sketch these are trimmed circles and sketch
fillets. In cadai an agent must compute every tangent point by hand. A profile union / cut and
a 2D fillet of profile corners let the agent write the outline from the drawing sizes.

## Acceptance criteria
- `a + b`, `a - b`, `a & b` on two profiles on the same plane give one profile (a planar face,
  holes allowed). Profiles on different planes give an error with a hint.
- A union whose result is two separate regions is an error ("profiles do not touch"), not two
  faces.
- `fillet2d(profile, radius)` (alias `profile.fillet(r)` when the first argument is a profile):
  rounds every corner of the profile; `at=[x, y]` (or a list of points) rounds only the corners
  nearest those points. Concave and convex corners both work.
- Analytic checks (provenance next to the values):
  - rect 60 × 40 + rect 40 × 60 centred → cross, area 60·40 + 40·60 − 40·40.
  - rect 60 × 40 − circle r 10 inside → area 2400 − π·100.
  - rect 60 × 40, fillet2d 5 → area 2400 − (4 − π)·25.
  - an L profile (two rects), fillet2d 3 at the concave corner → area + (1 − π/4)·9.
- Golden eval part from the oracle (build123d 2D booleans + `fillet` on vertices): a 2010-like
  Y outline extruded.
- Negative checks with line/col and a hint, nothing kept: a fillet radius too large for an edge;
  radius ≤ 0; `at=` point far from every corner.
- `cad spec` and the modeling skill mention them.

## Research

## Result
