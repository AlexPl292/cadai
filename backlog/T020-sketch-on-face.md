---
id: T020
title: Sketch on a selected planar face
status: done
priority: 7
depends: [T017]
---

## Goal
Most drawing features start "on this face": a boss on the top face, a pocket in a side face.
T017 gives profiles on fixed planes (XY, XZ, YZ, offsets, `plane(...)`). This task lets a
selected planar face be the sketch plane. Split from T017.

## Acceptance criteria
- A selection of exactly one planar face converts to a plane: origin, normal = outward face
  normal, a documented, deterministic local x axis (e.g. `part.face(">Z").plane()` or a face
  passed as `plane=`).
- Profiles, `extrude`, `pad` and `pocket` of T017 accept that plane; `pocket` on a face plane
  cuts into the part, `pad` grows out of it.
- Golden eval part with oracle values that uses a face plane for a pad and a pocket.
- A non-planar face or a selection of more than one face gives a clear error.

## Research
- Chosen: CadQuery `Workplane.workplane()` defaults, which LLMs know.
  - normal = outward face normal (the face descriptor's normal honors orientation).
  - origin = global origin projected onto the face plane (`centerOption="ProjectedOrigin"`), so local
    coordinates on a top face equal global x, y, like the global `at` of `hole`.
  - x_dir = Z × n (CadQuery `_computeXdir`), X when n = ±Z; so on side faces local y = +Z.
- Surface: a face selection is accepted wherever a plane is (`plane=`, `offset`), plus
  `face.plane(x_dir=...)` and `plane(face)`. No new kernel op; pad/pocket semantics of T017 already
  give "pad grows out, pocket cuts in".
- Rejected: build123d `Plane(face)` (origin = face centroid, x axis from the surface
  parametrization: not predictable for an agent); a `center=true` option (not needed by the criteria).
- Edge cases: edges, several faces, non-planar face, a normal argument, non-perpendicular x_dir,
  tilted faces (origin projection uses the centre of mass, which lies on the plane).

## Result
- Built: `face_plane` in `cad-lang` eval; plane args accept a one-face selection; `plane` of a face
  with optional `x_dir=`; grammar doc + example `face_sketch.cad`; eval part `face_sketch_block`
  (pad + 2 pockets on face planes, oracle build123d, analytic 47440 + 280π).
- Checks: 13 in the test commit + 2 from review; evals 12/12.
- Known limits: origin is always the projected global origin (no face-centre option); a face plane is
  a snapshot of the face, it does not follow later edits of the part.
