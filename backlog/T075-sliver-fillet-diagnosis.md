---
id: T075
title: Fillet errors name a sliver where a cut grazes a tangent edge
status: ready
priority: 3
depends: []
---

## Goal
A through pocket whose wall passes a little beyond the tangent line of a concave R20 profile
fillet cuts a sliver from that fillet face (here 0.113 mm wide, 0.36 mm² in area). The pocket rim then runs
over the tangent line, through a short spline edge on the R20 face. OCCT cannot fillet that rim at any radius (2,
1, 0.5 and 0.2 all fail). build123d fails the same way, and a raw `BRepFilletAPI_MakeFillet`
returns an invalid solid. Today the error says "fillet the failing ones with a smaller
radius": that cannot help, and leaving the rim edges out breaks the other rim edges (the rim is
one closed chain). If the pocket wall clears the tangent line by a small margin (apex at 25.8
instead of 26, tangent line at 25.887), the fillet works. If the wall cuts deeper into the
fillet face (27), it works too. Found in a dry run of ModelMania 2010 Phase 2
(swing arm, hub moved to the top: the window apex at x = 26 lies 0.113 past the R20 tangent
line at x = 25.887). Phase 1 of that year models without trouble: 40332.2 mm³ vs the
official 40332.28.

## Acceptance criteria
- Reproducer (language test):
  ```
  s = sqrt(40 * 40 + 46 * 46)
  nx = 8 * 46 / s
  nz = 8 * 40 / s
  xb = 35 + nx + 40 * (46 + nz - 8) / 46
  xc = 35 + nx + 40 * (46 + nz - 52) / 46
  side0 = polygon([[-30, 46], [35, 46], [75, 0], [112, 0], [112, 8], [xb, 8], [xc, 52], [112, 52], [112, 60], [-30, 60]], plane=XZ)
  side = side0.fillet2d(20, at=[[35, 46], [75, 0]]).fillet2d(10, at=[[xb, 8], [xc, 52]])
  body = extrude(side, 60, symmetric=true) & extrude(hull([circle(25), circle(12, at=[100, 0])]), 60)
  c = 69 / 0.87
  win = (hull([circle(17), circle(17 - 0.13 * c, at=[c, 0])]) - circle(26)).fillet2d(5)
  w = body.pocket(win.move(0, 0, 60), through=true)
  f = w.edges(min_z=45, max_z=46.5, min_x=20, max_x=40, min_y=-14, max_y=14).fillet(2)
  ```
  `f` is an error at `fillet`. The message says that the selected edges cross a sliver face
  (contains "sliver") and gives its place (a point with x within 0.2 of 25.94 and z within
  0.2 of 46) and its width or area. The hint tells the agent to move the cut wall so that
  it clears the tangent line or cuts clearly past it. It does not suggest a smaller radius.
- Following the hint works: the reproducer with `circle(25.8)` instead of `circle(26)`
  evaluates to a valid solid. The same is true with `circle(27)`.
- No false alarm: a fillet that fails for another reason, on a part without a narrow face, still gives
  the existing message (an existing fillet-failure check stays green, unchanged).
- The sliver is named only when it causes the failure (the same selection on the nudged
  `circle(25.8)` part does not mention "sliver").
- Spec (`cad spec`) and the modeling skill state the rule in one sentence each.

## Research
Filled in phase 2. Start points:
- Detect narrow faces next to the failing edges (e.g. `BRepGProp` area or the
  `ShapeAnalysis_FreeBoundsProperties`/`ShapeAnalysis_CheckSmallFace` width). The failing edges border the
  0.36 mm² cylinder face. A causality probe, as for the tangent contact diagnosis: name the sliver only
  when a tenth of the radius fails too.
- Try a kernel route before you settle on a diagnosis: `ShapeFix_Shape` before the fillet,
  `BRepFilletAPI_MakeFillet::SetParams` tolerances, removing the sliver by a fuzzy boolean.
  If one gives a valid solid with the expected volume, record it in the task Result and add a follow-up task.
  Do not change the acceptance criteria of this task.

## Result
Filled when closing.
