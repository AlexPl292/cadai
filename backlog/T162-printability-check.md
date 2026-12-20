---
id: T162
title: Printability check - overhangs, thin walls, bed fit, best orientation
status: ready
priority: 3
depends: []
touches: [cad-kernel, cad-lang]
---

## Goal
A slicer says late and vaguely that a part prints badly. cadai has the exact B-Rep, so it can
tell the agent early and precisely: "face 'roof' overhangs 70° over 12 cm² at z=30, needs
support; wall 0.6 mm at the snap tab is below 2 nozzle widths". This is an advantage over
mesh-based tools and fits the observation-first design.

## Acceptance criteria
- `printability(part, nozzle=0.4, max_overhang=45, bed=[x, y, z], up=[0,0,1])` returns, and
  the observation prints: overhang faces (area, worst angle, location, bridge vs overhang),
  thin walls (< 2 × nozzle) and small holes/pins (< nozzle), bed fit, support area estimate.
- `best_orientation(part)`: picks among stable flat-face orientations the one with least
  support area, ties by height; reports the candidates.
- Checks with analytic answers: a box (no supports), a T-shape (known overhang area), a 45°
  and a 60° chamfered roof (threshold), a sphere (support area formula), a 0.5 mm fin (thin
  wall), a part 1 mm larger than the bed. Oracle: formulas, written next to the values.
- `expect` can assert printability (e.g. `expect(printability(p).support_area, 0)`).

## Research
(empty)

## Result
(empty)
