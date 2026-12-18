---
id: T105
title: A round that ends against an obtuse wall works
status: ready
priority: 3
depends: [T103]
---

## Goal
OCCT (and build123d) cannot round an open rim chain whose end meets a wall at an obtuse
angle: a pocket rim that runs into a hub or tube inside the pocket. SOLIDWORKS does it: the
round runs on until the wall cuts it. ModelMania 2020 Phase 2 ("R1 ALL RED FILLETS" on
channel arms around a Ø22 tube) needs it. T103 gives an error with a working construction
order; this task makes the fillet itself work. Second part of the split goal "pocket rim
fillets work there" (split once, in T103).

## Acceptance criteria
Reproducer A (flat plate, pocket circle R20 at x = 18 around a hub island R11):
```
plate = extrude(rect(80, 80, center=true), 12)
win = circle(20, at=[18, 0]) - circle(11)
p = plate - extrude(win.move(0, 0, 3), 30)
result = p.edges(min_z=11.5, radius=20).fillet(1)
```
- `result` is a valid single solid. Its volume equals the volume of the same part built the
  T103 way (round the rim on the pocket without the island, then add `cylinder(11, 9)`
  at z = 3): build123d oracle of that construction, 1e-6 relative. (The two constructions
  give the same solid: the round ends where the hub wall cuts it.)
- The same at x = 16.
- Reproducer B (ModelMania 2020 Phase 2 rims, the reproducer of T103): `rims.fillet(1)` gives
  a valid single solid with volume below the volume of `p`.
- Regression: rounds that work today give the same volume (the gate's fillet tests).

## Research
Leads from T103:
- Prototype (OCP): `BRepAlgoAPI_Defeaturing` removes the hub wall (the island goes away),
  the rim round then works; fusing `p − D` back gives a valid solid but leaves a groove
  where the rim runs on through the island. Restore `(D − rounded) ∩ H` too, where H is the
  material side of the removed wall's surface (solid cylinder r 11 here).

## Result
