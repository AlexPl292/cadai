---
id: T019
title: Shell and hole features
status: done
priority: 7
depends: [T017]
---

## Goal
Hollow parts (shell) and standard holes (simple, counterbore, countersink) on a selected face.
Split from the original T006.

## Acceptance criteria
- `shell(part, open_faces, thickness)` with faces from the selectors; inward thickness.
- `hole(part, face, at, diameter, depth or through)`; counterbore and countersink variants.
- Each feature has a golden eval part with oracle values.
- Shell failure gives a clear error naming the feature and the selected faces; nothing is kept.

## Research

Shell
- Kernel `shell(shape, faces, thickness, tag)`: `BRepOffsetAPI_MakeThickSolid::MakeThickSolidByJoin`
  with offset `-thickness` (inward), `BRepOffset_Skin`, `GeomAbs_Arc` join (build123d `offset`
  default `Kind.ARC`). Needs `TKOffset`. Faces are indices into `Kernel::faces`.
- Tags: history via `propagate`; every result face that is not a face of the input (the inner
  walls) and its edges get `tag`.
- Result check: valid, 1 solid, volume below the input volume. Any failure is an `Err`; the
  language turns it into a statement error, so nothing is kept (the eval is atomic).
- Language: `shell(part, faces, thickness)`, aliases `hollow`; `part.faces(">Z").shell(2)` like
  `edges(...).fillet(r)`. A selection parameter generalizes from edges to faces.
- Rejected: outward / both-sided thickness (not asked; negative thickness is an error with a
  hint); closed hollow (no open face): the selection must not be empty.

Hole
- Built in the language from existing kernel ops: a half cross-section of the hole tool
  (plain, counterbore, countersink) on a plane that contains the hole axis, `revolve` 360°,
  tagged with the statement name, `part − tool` with the "removes nothing" check (`cut_some`).
  No new kernel op. Plane: origin = `at`, x_dir ⊥ n, normal = n × x_dir, so local y = −n
  (into the material).
- API (CadQuery names, which LLMs know): `hole(part, face, at, diameter, depth | through=true,
  cbore_diameter, cbore_depth, csk_diameter, csk_angle=82)`. Depth = total depth from the face.
  `csk_angle` is the included angle, default 82° as in CadQuery and build123d.
- `face`: selection of exactly one planar face; the hole goes against its outward normal.
  `at`: global 3D point on the face plane, or a list of them (one hole each).
  A 2D `at` needs a face coordinate system → T020; rejected here.
- Flat bottom (build123d `Hole` default). Through = past the far side of the part bbox.
- Edge cases (errors): 0 or >1 faces, non-planar face, `at` off the face plane (distance given),
  depth and through both or neither, cbore and csk together, cbore without both values,
  cbore/csk diameter not larger than the hole, cbore_depth ≥ depth, countersink deeper than
  the depth, csk_angle outside (0, 180), a hole that removes nothing.
- Known limit: `at` inside the face plane but outside the face boundary is accepted if the
  tool still cuts material elsewhere.

## Result
- Kernel `shell(shape, faces, thickness, tag)` (`BRepOffsetAPI_MakeThickSolid`, inward, arc
  joins). Inner walls and their edges carry the tag; the rim of an open face keeps its history
  tags only. Errors: thickness ≤ 0 / non-finite, no faces, bad index, OCCT failure, invalid
  result, not one solid, volume not reduced. Hint depends on thin vs thick.
- Language `shell` [hollow, shelled], `hole` [drill]: plain, blind (flat bottom), through,
  counterbore, countersink (default 82°), several points per call; face selections bind like
  edge selections (`part.faces(">Z").shell(2)`, `top.hole(at=...)`).
- Evals: `shelled_box` (filleted box shelled, 11960 + 418π), `hole_plate` (4 holes,
  48000 − 508.584π); both oracle build123d, cross-checked analytically. Evals 11/11.
- Checks: 6 kernel + 20 language in the test commit, 2 from review.
- Known limits: `at` is a global 3D point (face-local 2D needs T020); a point in the face plane
  but outside the face boundary is accepted if the tool cuts material elsewhere; shell is
  inward only.
