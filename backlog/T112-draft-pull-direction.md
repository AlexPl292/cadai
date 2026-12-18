---
id: T112
title: Draft about an inclined neutral plane with a separate pull direction
status: in-progress
priority: 2
depends: []
---

## Goal
Moulded parts often change draft direction along a sloped parting line: a wall leans in above
an inclined surface and out below it (ModelMania 2004 Phase 2: a plateau top replaced by a 20°
plane; walls drafted 15° toward the vertical pull on both sides of that plane). cadai's `draft`
takes the pull direction from the neutral plane normal, so a vertical pull with an inclined
neutral plane cannot be written. With the inclined plane as neutral plane, the walls tilt
relative to its tilted normal, and a cylindrical wall fails ("the faces next to it cannot be
extended to meet it"). OCCT's `BRepOffsetAPI_DraftAngle::Add(face, direction, angle,
neutral_plane)` takes the direction and the neutral plane separately: in the oracle
(OCP 8.0.1) a box with its 4 side faces drafted 15° with direction +Z about the plane through
(0, 0, 20) with normal (0, sin 20°, cos 20°) builds a valid solid; a cylinder does not.

## Acceptance criteria
- `draft(part, faces, angle, neutral_plane, pull=<vector>)` (name chosen in Research, e.g.
  `pull=Z`); without `pull` the behaviour is unchanged (pull = plane normal).
- Box `box(40, 60, 60).move(-20, -60, 0)`, its 4 side faces, 15°, neutral plane
  `plane(origin=[0, 0, 20], normal=[0, sin(20), cos(20)])`, `pull=Z`: a valid single solid
  whose volume matches an analytic formula within 1e-6 relative (derive it in Research from
  the plane positions of the tilted faces; cross-check with the OCP oracle and write both
  next to the value). The sign follows the existing rule: a positive angle removes material
  on the pull side (the walls lean in above the hinge line, out below it).
- The same with `pull=Z` and a neutral plane perpendicular to Z gives the same solid as
  today's `draft` with that plane (volume equal within 1e-9 relative).
- A cylindrical or conical face with a neutral plane that is not perpendicular to its axis,
  or with `pull` not along its axis, gives an error that names the face, says why (the hinge
  is not a circle, OCCT cannot tilt it), and gives a way out proven by another check (e.g. a
  neutral plane perpendicular to the pull through a chosen height).
- Errors: a zero `pull` vector; `pull` parallel to the neutral plane. Clear text, no panic.
- Spec text in `cad spec` (draft section) and the GBNF/grammar if the syntax changes.
- Regression: `draft.rs`, `draft_fused.rs`, `draft_split_faces.rs`, `draft_hang.rs` stay green.

## Research
Filled in phase 2.

## Result
Filled when closing.
