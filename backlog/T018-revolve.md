---
id: T018
title: Revolve a profile
status: done
priority: 7
depends: [T017]
---

## Goal
Turned parts (shafts, bushings, pulleys) are made by revolving a profile. Split from the
original T006.

## Acceptance criteria
- `revolve(profile, axis, angle=360)` for the profiles of T017; partial angles; add or cut.
- Golden eval part with oracle values.
- A profile that crosses the axis gives a clear error, not an invalid solid.

## Research

Kernel (`cad-kernel`): `revolve(profile, origin, axis, angle_deg)` = `BRepPrimAPI_MakeRevol`
(build123d `revolve` uses the same call, so face/edge counts match the oracle). Positive angle =
right-hand rule about `axis`. Input checks: finite values, non-zero axis, 0 < |angle| ≤ 360,
the shape is a planar face.
- The axis must lie in the profile plane (direction ⊥ normal, origin on the plane). An axis
  normal to the plane sweeps the face inside its own plane (no volume); an oblique axis is rare
  for turned parts and can self-intersect. Rejected with a hint (profile on XZ, axis Z).
- Crossing check: transform the face into a frame with x = axis, z = plane normal; the tight
  bounding box (`BRepBndLib::AddOptimal`, exact for arcs) gives the signed distance range
  across the axis. Both sides beyond tolerance = crosses → error. Touching the axis (an edge on
  it, or one vertex) is valid (shaft, double cone).

Language (`cad-lang`), names from build123d/FreeCAD PartDesign:
- `revolve(profile, angle=360, axis=Z, origin=[0, 0, 0])` → new solid (aliases `revolved`,
  `lathe`). Angle second, so `p.revolve(90)` reads naturally (CadQuery puts angle first too).
- `revolution(part, profile, ...)` = part ∪ revolve (FreeCAD Revolution; aliases
  `revolve_add`). `groove(part, profile, ...)` = part − revolve (FreeCAD Groove; aliases
  `revolve_cut`, `cut_revolve`); a groove that removes nothing is an error, like `pocket`.
- The solid and its faces carry the statement name as tag.

Rejected:
- Axis given in plane coordinates (CadQuery `axisStart/axisEnd`): global vectors match
  `rotate(axis=, origin=)`, which agents already use here.
- Axis as a selected edge (FreeCAD): needs edge → line conversion; later if agents ask.
- Allowing out-of-plane axes: little use, hard to validate; known limit.

Edge cases: profile crossing the axis, profile touching it at a point, axis ⊥ plane, axis
parallel to the plane but off it, angle 0, |angle| > 360, negative angle, zero axis, a solid
instead of a profile, groove that removes nothing.

## Result
- Kernel: `revolve(profile, origin, axis, angle_deg)` (`BRepPrimAPI_MakeRevol`). Errors: non-finite
  input, zero axis, angle 0 or |angle| > 360, a solid instead of a profile, axis direction not
  parallel to the plane, axis origin off the plane (message gives the distance and an origin on
  the plane), profile crossing the axis (tight bbox in the axis frame, so arcs count).
- Language: `revolve` (aliases `revolved`, `lathe`), `revolution` (`revolve_add`), `groove`
  (`revolve_cut`, `cut_revolve`); `angle=360, axis=Z, origin=[0, 0, 0]`; tags = statement name.
  `pocket` and `groove` share the "removes nothing" check. Grammar doc + example `turned_shaft.cad`.
- Checks: 13 kernel + 14 language in the test commit, 1 language review check; all red first.
  Eval parts `stepped_shaft` (V = 8122π) and `pipe_elbow` (V = 45π² + 135π): oracle matches the
  analytic cross-check; cadai matches the oracle incl. face/edge/vertex counts.
- Gate: green, evals 9/9.
- Known limits: the axis must lie in the profile plane (no oblique axes); axis is given as global
  vectors, not as a selected edge; a `revolution` that misses the part gives 2 solids (→ T021).
