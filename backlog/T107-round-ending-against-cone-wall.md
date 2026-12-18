---
id: T107
title: A round that ends against a conical (drafted) wall works
status: in-progress
priority: 4
depends: [T105]
---

## Goal
T105 rounds a rim that ends against an obtuse plane or cylinder wall (a hub inside a
pocket). Cast and moulded parts have drafted hubs: the wall is a cone, and the fillet
still fails (T103 diagnosis). The fallback needs the material side of a cone.

## Acceptance criteria
Reproducer (the input of T103's test-fixed single-edge check):
```
plate = extrude(rect(80, 80, center=true), 12)
p0 = plate - extrude(circle(20, at=[18, 0]).move(0, 0, 3), 30)
p = p0 + cone(13, 11, 9).move(0, 0, 3)
result = p.edges(min_z=11.5, radius=20).fillet(1)
```
- `result` is a valid single solid with the build123d volume of the same part built by
  rounding the rim of `p0` first and then adding the cone (oracle, 1e-6 relative).
- T103's check `round_ending_against_the_hub_wall_names_the_wall` uses this input; it needs
  a new failing input in a `test-fix` commit (e.g. a sphere or torus wall), with the proof.
- Regression: the gate's fillet tests.

## Research

## Result
