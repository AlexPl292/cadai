---
id: T097
title: Shell a part whose convex rounds are not larger than the wall
status: done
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
Chosen: a fallback in the kernel shell. When BRepOffsetAPI_MakeThickSolid throws, or returns
something that is not one valid solid smaller than the part, and the part has convex rounds
(cylinder, torus tube, sphere with the material inside) of radius ≤ t that are not open
faces: remove those rounds with BRepAlgoAPI_Defeaturing (neighbours extended to sharp edges),
shell the sharp part, find the sharp edges on the hollow part (edges that are no image of a
part edge; matched after the shell by middle point and length, outer faces keep their
place), and fillet them again with the radius of the nearest removed round. The round faces
keep the tags of the removed round. If any step fails, the shell's own result or error is
kept, so other failures keep their messages.
Prototype results (cad eval): r = 3 → 21221.5, r = 4 → 21101.3 (both = formula), r = 4.001
and 5 unchanged (normal path), thickness 25 keeps "too large", the knob (R4 plan corners,
4 wall) shells. A box with every edge R3 and t = 4 returned an unchanged solid from
MakeThickSolid ("not one hollow solid"); with the fallback 20485.08 = formula (12 quarter
rounds + 8 sphere octants − 52 × 32 × 16), so it is a check too.
Rejected:
- GeomAbs_Intersection join (+ remove internal edges): still fails for r = 3 and 4.
- Error with a hint only: the fallback works, and an agent would have to rebuild its history.
- Inner solid = offset of the closed solid, then part − inner: the same collapsing offset.
Edge cases: a round on an open face edge (the sharp edge must still exist after the shell,
else the fallback fails and the error stays); mixed radii (each sharp edge gets the radius of
its nearest removed round).

## Result
- Built: `shell_without_small_rounds` in the shim, the fallback described in Research. The
  normal shell result is used only if it is one valid solid with less volume than the part;
  else the fallback runs; if that fails too, the first result or error is kept.
- Numbers: r = 4 → 21101.3096, r = 3 → 21221.4867, every edge R3 → 20485.0794 (all = formula
  within 1e-6); r = 5 unchanged; thickness 25 keeps "too large". ModelMania 2006 knob
  (R4 plan corners, 4 wall) shells.
- Remade rounds keep the tags of the removed round; inner faces get the statement tag.
- Known limits (→ T099): the fallback fails when the open face is next to an R t round
  (rim t wide), and for convex cylinders that are not fillets (pins r ≤ t); then the old
  "too large" message stays.
