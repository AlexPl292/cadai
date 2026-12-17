---
id: T058
title: Profile booleans and 2D corner fillets
status: done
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
- Booleans: `BRepAlgoAPI_Fuse/Cut/Common` on the two faces, then
  `ShapeUpgrade_UnifySameDomain` merges the coplanar pieces and collinear edges into one face
  (a plain fuse of faces keeps them split along the shared edges). Face count after unify:
  1 → profile; 0 → "no area" error; >1 → "do not touch" (union) / "splits" (cut, common).
  The result face is turned to the normal of the left operand; the result keeps its plane.
- Same plane: normals parallel (either sign) and the origin of `b` on the plane of `a`
  (tolerance 1e-7). Checked in the evaluator, error at the operator.
- 2D fillet: `BRepFilletAPI_MakeFillet2d(face)` + `AddFillet(vertex, r)` (build123d
  `fillet(vertices, r)` on a face uses the same class). Corners = vertices where two edges meet
  with a tangent break (> 1e-6 rad); the seam vertex of a circle and a collinear joint are no
  corners. A status other than `IsDone` → error ("radius too large for an edge").
- `at=`: each point (plane coordinates) picks the nearest corner; a corner farther than
  max(radius, 1) is an error that names the nearest corner. Points map to 3D through the plane.
- `fillet` / `round` / `rounded` with a profile as first argument dispatch to `fillet2d`
  (like `offset` → `offset2d`).
- Rejected: `ChFi2d_FilletAPI` (works on two edges, not a face); merging with a 2D polygon
  library (curves are arcs, OCCT already has them).
- Review: `MakeFillet2d` on a face with holes gives an invalid face, so each boundary is
  rounded as its own region and the holes are cut afterwards. Faces with opposite normals do
  not merge in a fuse, so `b` is turned to the normal of `a` first.

## Result
- `profile + profile`, `-`, `&` (one profile, plane of the left operand);
  `fillet2d(profile, r, at=)` [fillet_2d, sketch_fillet, round_corners]; `fillet`/`round` on
  a profile dispatch to it.
- Kernel: `Kernel::profile_boolean`, `Kernel::profile_corners`, `Kernel::fillet_profile`.
- Checks: 21 language tests + 2 review checks, 1 CLI spec/skill test, golden part
  `fillet2d_y_bracket` (build123d `BuildSketch` + `fillet`, V = 32302.045). Gate green, 19/19
  evals, GBNF pytest 20/20.
- Limits: a profile is one region (no multi-region profiles); `at=` picks a corner within
  max(radius, 1); corners where more than two edges meet are not rounded.
