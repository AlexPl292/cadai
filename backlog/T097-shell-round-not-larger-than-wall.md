---
id: T097
title: Shell a part whose convex rounds are not larger than the wall
status: ready
priority: 2
depends: []
---

## Goal
A rounded box with R4 vertical corners and a 4 thick shell is a common molded part
(ModelMania 2006 knob: plan outline with R4 corners, "4.00 WALL THICKNESS TYP."). cadai's
shell fails with "OCCT raised Standard_ConstructionError ... thickness likely too large"
whenever a convex round has a radius ≤ the thickness: the inward offset of the round
collapses to a line. SOLIDWORKS shells it: the inner corner becomes sharp. The agent gets a
wrong reason and no way out. Make the shell work, or (if research proves it cannot be done
in the engine) give an error that names the round and a way that works.

## Acceptance criteria
Reproducer (dry run, 2026-12-18, OCCT 7.9.3):
```
b = extrude(rect(60, 40, center=true).fillet2d(4), 20)
result = b.shell(b.faces(">Z"), 4)
```
Probed: corner radius 3, 3.999, 4 fail; 4.001 and 5 work.
- Analytic volume of the expected shell for corner radius r ≤ t = 4 (inner outline is the
  sharp 52 × 32 rectangle, floor 4 thick):
  V(r) = 20·(2400 − (4 − π)·r²) − 16·(52·32); V(4) = 21101.30964914873, V(3) = 21221.486677646157.
- Preferred: `result` is valid with V(4) within 1e-6 relative, and r = 3 gives V(3).
- If the engine cannot do it (proof in Research): the error names the round face(s)
  (radius and place), says the radius is not larger than the thickness, and does not say
  "thickness ... too large". Its hint gives a way that works; a check follows the hint
  (e.g. shell the sharp box, then fillet the outer vertical edges R4) and gets V(4).
- Negative: a shell that fails for another reason (thickness 25 on this box) keeps the
  existing "too large" message, not the new one.
- Shells that work now keep their volumes (existing shell checks and evals unchanged).

## Research
Filled in phase 2. Ideas to try: BRepOffsetAPI_MakeThickSolid with GeomAbs_Intersection join
or other options; defeature the small rounds (BRepAlgoAPI_Defeaturing), shell, then round
the outer edges again; inner solid = offset of the closed solid, then part − inner.
Fillet after shell already works in cadai: the sharp box shelled, then R4 on the outer
vertical edges, gives 21101.3.

## Result
Filled when closing.
