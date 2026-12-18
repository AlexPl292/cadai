---
id: T075
title: Fillet errors name a sliver where a cut grazes a tangent edge
status: done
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
Findings:
- The sliver is the R20 fillet face between its tangent line x = 25.887 and the window
  wall (apex x = 26): cylinder, area 0.363, centre (25.932, 0, 46). Its boundary is the tangent line
  (4.834 long) and the spline where the window wall meets the R20 face (4.841). The rim chain
  runs R5 → R26 arc → spline (on the sliver) → R26 arc → R5.
- Kernel routes, tried in build123d/OCP 0.14 on the same body (no bore): plain
  `BRepFilletAPI_MakeFillet` builds a compound of 56153.7 mm³ (body 59967.6), invalid;
  `ShapeFix_Shape` (precision 1e-5) before the fillet: same; `SetParams` tolerances 1e-4 and 1e-3: same
  invalid compound; 1e-2: exception "BSpline curve: Knots interval values too close". No
  kernel route, so the task delivers the diagnosis.
- Nudges: window `circle(25.8)` (wall on the flat face) and `circle(26.5)`/`circle(27)`
  (wall clearly on the R20 face) fillet the whole rim; valid.

Approach:
- Kernel query `face_edges(shape, face)`: indices into the `edges` list of the edges that bound
  the face. The width estimate is computed in the language layer: w = 2 · area / perimeter. This is
  the strip width for a long thin face; the sliver gives 0.075 (its largest width is 0.113).
- Fillet/chamfer error path, after the tangent contact check: faces that border an edge of
  the tangent chain of the selected edges (the chain walk of the contact check, now a shared
  helper) with w < size / 2 are slivers. Name them only if a tenth of the size fails too
  (causality, as for contacts). Message: "sliver face (cylinder, area 0.363, width about
  0.075) at (x, y, z)". Hint: no radius helps; move the cut wall off the tangent line (onto the
  flat face) or clearly past it; e.g. change the cut profile by 0.2.

Rejected:
- Width from `ShapeAnalysis_CheckSmallFace`: it finds spot and strip faces only below a fixed
  tolerance, which here is far below 0.1 mm.
- Auto-nudging the cut: it changes the geometry silently (≈ 46 mm³ here).

Edge cases:
- A legitimately narrow face (a 0.3 step) next to edges that fail for radius: the causality
  probe keeps the old message (check with `box(10,10,10) + box(10,5,10.3)`, R6 fails and
  R0.6 works).
- A face with no edges listed (closed sphere): no perimeter, so it is skipped.

Start points (from planning):
- Detect narrow faces next to the failing edges (e.g. `BRepGProp` area or the
  `ShapeAnalysis_FreeBoundsProperties`/`ShapeAnalysis_CheckSmallFace` width). The failing edges border the
  0.36 mm² cylinder face. A causality probe, as for the tangent contact diagnosis: name the sliver only
  when a tenth of the radius fails too.
- Try a kernel route before you settle on a diagnosis: `ShapeFix_Shape` before the fillet,
  `BRepFilletAPI_MakeFillet::SetParams` tolerances, removing the sliver by a fuzzy boolean.
  If one gives a valid solid with the expected volume, record it in the task Result and add a follow-up task.
  Do not change the acceptance criteria of this task.

## Result
- Kernel query `face_edges(shape, face)` (indices into `edges`). Language: `tangent_chain`
  is now shared by the contact and sliver checks. `slivers_on_chains` finds faces with
  2·area/perimeter < size/2 that border the tangent chain of the selected edges. They are
  named only if a tenth of the size fails too. That probe runs once for both checks (`OnceCell`).
- Reproducer message: "sliver face (cylinder, area 0.3631, width about 0.0751) at
  (25.9324, 0, 45.9999)". The hint: no radius helps; move the wall back onto the flat face
  (e.g. by 0.2) or clearly past the line (by 0.5 or more).
- Checks: 4 tests in `crates/cad-lang/tests/sliver_fillet.rs`. 2 failed first for the expected
  reason. The nudge check and the no-false-alarm check pass by design.
- No kernel fix: build123d/OCCT fail the same way. ShapeFix and fillet tolerances give
  invalid solids (see Research).
- Known limits: the width is an estimate (0.075 against the true largest width 0.113). A sliver that is
  not next to the tangent chain of the selected edges is not named.
