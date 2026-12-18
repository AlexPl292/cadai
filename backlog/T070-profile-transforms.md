---
id: T070
title: Move, rotate and mirror profiles
status: done
priority: 5
depends: []
---

## Goal
A profile is fixed to the plane it was drawn on. `win.move(0, 0, 100)` fails with "argument
`shape` of `move` must be a shape, got a profile". To pocket the same window from the top and
the bottom (ModelMania 2025 dry run) the agent must write the whole profile expression twice,
once with `plane=XY.offset(100)` on every primitive. build123d and CadQuery let a sketch be
located or moved (`Location * sketch`, `Plane * sketch`), so agents expect it.

## Acceptance criteria
- `move`, `rotate` and `mirror` accept a profile and return a profile: the same outline and
  holes, on the transformed plane (origin, normal and x direction transformed). Any rigid
  transform keeps a planar profile planar.
- Checks (analytic):
  - `extrude(rect(10, 20).move(0, 0, 5), 3)` has bbox z 5..8, volume 600.
  - `rect(10, 20).rotate(90, X)` extruded by 3: bbox y -3..0, z 0..20 (XY turned about X:
    normal -Y), volume 600.
  - `circle(5).mirror(XY)` extruded by 2 goes to z -2..0 (normal -Z), volume 50π.
  - A profile with a hole (`circle(10) - circle(4)`) moved keeps the hole: extruded volume
    84π·h.
  - Pocket a window profile from the top with `win.move(0, 0, h)`: same volume as the same
    profile written with `plane=XY.offset(h)`.
- `+`/`-` of a moved profile with a profile drawn on the target plane works (same plane).
- Error with position and hint when a transform gets a profile and an argument it cannot use
  (e.g. `mirror(profile, keep=true)`: a profile union with its mirror must be on one plane;
  allow it when the mirror plane is perpendicular to the profile plane, else an error).
- `cad spec` and the modeling skill mention it.

## Research
- A profile value is `(face, Plane)`. The kernel transforms (`translate`, `rotate`, `mirror`)
  already work on any shape, a face included. Chosen: in `Op::Move/Rotate/Mirror` check
  whether slot 0 holds a profile; transform the face with the kernel and the plane
  analytically (Rodrigues for rotate, reflection for mirror).
- Rejected: separate builtins (`move2d`, ...): agents write `.move(...)` and expect it to work.
- Rejected: rebuild the profile from its plane after the transform: holes and fillets would be
  lost.
- Edge case: a mirror gives a left-handed `Geom_Plane`. `face_normal` in `shim.cpp` read
  `Axis().Direction()`, which is opposite to the true surface normal there. Because of this,
  profile booleans did not merge a profile with its image ("2 separate regions"). Fixed with
  `gp_Ax3::Direct()`.
- Edge case: `mirror(keep=true)` makes a 2D union only when the image lies on the same plane
  (mirror plane perpendicular to the profile plane). In any other case it is an error at `keep=`.

## Result
- Built: `move`, `rotate` and `mirror` take a profile and return a profile on the transformed
  plane. `mirror(profile, keep=true)` makes a 2D union. A non-perpendicular mirror plane is an
  error. An image that does not touch the profile is an error.
- Kernel: `face_normal` handles mirrored (left-handed) planes. This also fixes `fillet2d` and
  `offset2d` on mirrored profiles.
- Checks: 13 language and 1 CLI. All failed first with the expected type error. All are
  analytic.
- Known limit: plane coordinates (`at=` of `fillet2d`) move with the profile. After a mirror,
  the local x axis is mirrored too. The spec states this.
