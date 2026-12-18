---
id: T103
title: Fillet error names a round that must end against a wall
status: done
priority: 2
depends: []
---

## Goal
A pocket rim whose round must end against a wall that meets the pocket wall at an obtuse
angle (a hub or tube inside the pocket) cannot be rounded by OCCT at any radius; build123d
fails the same way. cadai says "fillet the failing ones with a smaller radius" (several
edges) or "change the radius" (one edge), which cannot help, so an agent loops on radii.
A construction that works: round the rims on the part without the wall (cut the pocket
without the island), then add the wall's solid back (`+ cylinder(...)`); the round then
ends inside the added solid. Found in a dry run of ModelMania 2020 Phase 2 (channel arms
around a Ø22 tube, "R1 ALL RED FILLETS"). This task is the first part of the split goal
"pocket rim fillets work there"; the kernel fallback is T105.

## Acceptance criteria
Reproducer A (flat plate, pocket circle R20 at x = 18 around a hub island R11, 9 deep):
```
plate = extrude(rect(80, 80, center=true), 12)
win = circle(20, at=[18, 0]) - circle(11)
p = plate - extrude(win.move(0, 0, 3), 30)
result = p.edges(min_z=11.5, radius=20).fillet(1)
```
- The last statement is an error at `fillet`. The message names the wall where the round
  ends: the word "cylinder", the radius 11, and both end points of the rim (analytic: the
  circles (x − 18)² + y² = 400 and x² + y² = 121 meet at x = 1.25, y = ±10.928746, z = 12;
  each within 0.05). The message does not say "smaller radius" and does not say "Change
  the radius".
- The hint tells to round the edges before the wall exists and add its solid back (the
  text contains "before" and "add").
- The way of the hint works: `p0 = plate - extrude(circle(20, at=[18, 0]).move(0, 0, 3), 30)`,
  `o = p0.edges(min_z=11.5, radius=20).fillet(1)`, `result = o + cylinder(11, 9).move(0, 0, 3)`
  is a valid solid with the build123d volume of the same construction (oracle, 1e-6 relative).
- Reproducer B (ModelMania 2020 Phase 2 channel arms on a conical top, several edges):
  ```
  h = 4
  ap = 35 + 6 / sin(h)
  w = (ap + 5) * tan(h)
  arm = hull([circle(6, at=[-35, 0]), [5, w], [5, -w]])
  t = ap * tan(h) / (sin(60) + 0.5 * tan(h))
  plan = (arm + arm.rotate(120) + arm.rotate(240)).fillet2d(30, at=[[t * cos(120), t * sin(120)], [t, 0], [t * cos(240), t * sin(240)]])
  sec = polygon([[0, 0], [44, 0], [44, 6 - 3 * tan(22)], [11, 6 + 30 * tan(22)], [11, 22], [0, 22]], plane=XZ)
  body = extrude(plan, 22) & revolve(sec)
  win = plan.offset2d(-3) - circle(11) - circle(7, at=[-35, 0]) - circle(7, at=[17.5, 30.3109]) - circle(7, at=[17.5, -30.3109])
  p = body - extrude(win.move(0, 0, 3), 30)
  rims = (p.edges(created_by=body, min_z=5) & p.edges(created_by=p)) - p.edges("|Z") - p.edges(radius=11)
  result = rims.fillet(1)
  ```
  is an error that names a cylinder wall of radius 11 and does not say "smaller radius".
- No false alarm: Reproducer A with the pocket at x = 26 (`circle(20, at=[26, 0])`, the
  rim meets the hub at an acute angle) still rounds (valid solid).
- No regression: the existing fillet diagnosis checks still pass (the gate covers them).

## Research
Plan dry run (ModelMania 2020 Phase 2) and this iteration:
- The original criteria asked for the fillet itself to work. Probes showed the cone is not
  the cause: a flat top fails the same way (5 of 15 rims). A pocket without the hub island
  works. The rims that fail are open chains (side wall rim → R33 arc rim) that end where the
  R33 wall runs into the hub circle R11.
- Minimal case (Reproducer A): R20 pocket at x = d around the R11 hub. d = 16, 18 fail in
  cadai and in build123d (`fillet` and OCP `BRepFilletAPI_MakeFillet`); d = 22, 26, 28,
  29.5 work. The angle between the two walls at the end point decides it (obtuse fails).
- Tried before the fillet, none helps: `ShapeUpgrade_ShapeDivideClosed`,
  `ShapeUpgrade_UnifySameDomain`, `ShapeFix_Shape`, `cone()` instead of `revolve`, other
  seam angles. The line/arc joins of `offset2d` are exactly tangent (0° between normals).
- Kernel fallback prototype (OCP): defeature the end wall (`BRepAlgoAPI_Defeaturing`), round,
  fuse the removed material back. Valid, but it leaves a groove where the rim runs on
  through the island (the removed round must be restored inside the wall's half-space).
  Too big for this step → T105 (the fillet itself works).
- Working construction (agent side), checked on the full Phase 2 part: cut the channels
  without the hub, round the rims, add the tube, then the concave edges. Chosen as the hint.
- Chosen: kernel query for the faces at the open ends of the selected chains that hold no
  selected edge (end walls); the error branch runs after the existing causes when an edge
  at such an end fails alone. Reproducer A works up to R0.38 (R0.5 fails), so the branch
  does not require a tenth of the radius to fail: it bisects for the largest size that
  works and names it; with none (Reproducer B) it says no size helps.

## Result
- Built: kernel query `end_walls` (faces at open chain ends that hold no selected edge;
  a tangent continuation is not an end). Fillet/chamfer error branch after the existing
  causes: an edge at such an end fails alone → names the walls (type, radius, tags,
  centre) and end points; bisects for the largest working size (2 digits, rounded down);
  hint: apply the fillet before the wall exists, then add the wall's solid back.
- Reproducer A: names cylinder R11 and (1.25, ±10.9287, 12); R0.38 works (checked).
  Reproducer B: names the R11 walls, "a tenth of the radius fails too".
- Way out: valid, = build123d 67365.26335327876 (quadrature cross-check 1.5e-11).
- Checks: f07e761 (4; 2 red first, way-out and acute pass by design), test-fix df02cd9.
- Review: no major, 5 minor, all fixed (wording, wall locations, task text, journal proof).
- Limits: `end_walls` reports the third face at any open chain end (box corner too); the
  branch relies on the earlier diagnoses and the fail-alone test to avoid false alarms. The
  2-digit rounded size is not re-probed. The fillet itself is T105.
