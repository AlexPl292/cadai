---
id: T091
title: Full round of a slot or window end (concave)
status: done
priority: 3
depends: []
---

## Goal
Drawings put "FULL ROUND" on the ends of slots and windows: the flat end face between the
slot's top and bottom faces becomes a half round of radius w/2 tangent to both (SOLIDWORKS
full round fillet on a concave face set; ModelMania 2015 drawing "MODEL MANIA 2014",
"6X FULL ROUND" on the window ends of Phase 1, "4X FULL ROUND" in Phase 2). `full_round`
rounds only rib tops: on a slot end it says "its parallel side faces face each other (a slot
or pocket wall, not a rib)". The only way out today is to build the round end by hand
(offset prism + cylinders + intersection), which needs trigonometry for every end. Found in
the Plan of 2026-12-18 (dry run of ModelMania 2015 Phase 1).

## Acceptance criteria
- `full_round(part, face)` accepts a planar face whose two side neighbours are parallel planes
  facing each other (a slot end): it adds material so that the face becomes a half round of
  radius w/2 (w = distance of the side planes) tangent to both sides and to the face middle.
  The round face gets the statement name as tag. The result passes `BRepCheck`.
- Block with a through slot: `b = box(40, 20, 10) - box(20, 20, 4).move(10, 0, 3)`, then
  `b.face("+X", max_x=11).full_round()` (the end at x = 10, facing into the slot):
  volume = 8000 − 1600 + 20·(4·2 − π·2²/2) = 6560 − 40π (analytic: the added region per unit
  length is the 4 × 2 rectangle minus the half disk of radius 2), within 1e-9 relative; one
  new cylinder face of radius 2; bbox unchanged (0..40, 0..20, 0..10).
- Both ends of that slot (two statements) give 8000 − 1600 + 2·(160 − 40π) = 6720 − 80π
  within 1e-9 relative.
- A pocket end whose two side walls are not parallel (a tapered pocket from the top, e.g. a
  trapezoid profile) gives an error that names the face and says what is needed; not a panic
  and not a wrong solid.
- The rib checks of `full_round` stay green. Two T068 checks assert the old limit (a slot end
  is refused; a fillet of slot end edges must not point to `full_round`); they contradict
  this task and are replaced in a `test-fix` commit by checks of the new behaviour: the
  vertical slot end of `box(40, 20, 10) - box(10, 4, 20).move(15, 8, -5)` rounds to
  V = 8000 − 400 + 10·(4·2 − 2π) = 7680 − 20π (analytic), and that fillet hint names
  `full_round`.
- Spec text (`cad spec`) and the modelling skill mention the slot-end use with a short example.

## Research
- Current code (`full_round` in `crates/cad-lang/src/eval.rs`): `round_sides` finds the side
  pair (planar neighbours whose normals, projected off the face normal n, are antiparallel);
  sides facing each other set `facing_each_other` and are skipped. Build: part − (S − C), S =
  slab between the side planes from the face to the tangent depth, clipped by the half-spaces
  of the end planes; C = cylinder tagged with the statement.
- Chosen: the mirror image of the rib case. A concave pair (sides facing each other, both
  perpendicular to the face) is used only when no convex pair fits. Axis at middle + n·r (in
  the void), r = w/2; S = slab from the face to the axis plane (depth r along +n), clipped by
  the end planes as before; result = part + (S − C). The sides must reach at least r from the
  face along +n (else the fill sticks out of the slot): error naming the face.
- No face-length condition for the concave case (a window end through a 5 wall is 5 long
  with w = 10; SOLIDWORKS rounds it).
- Drafted concave sides (pocket walls drafted by the same angle) are refused with a message:
  the radius formula and slab differ; no drawing needs it yet. A taper ≤ 10° projects to an
  "equally drafted" pair, so the negative check uses a steep trapezoid (±16.7°), which no
  pair matches.
- Rejected: two fillets of r slightly below w/2 (sliver face, T068); `BRepFilletAPI` with
  r = w/2 (fails, the blends consume the face).
- Edge cases: the end planes are outer faces (through slot) or slot walls (closed slot in
  plan); a cylinder end neighbour stays refused (T092).

## Result
- Built: `round_sides` keeps a concave pair (sides facing each other, both perpendicular to
  the face) and uses it when no rib pair fits; no face-length rule for it. `full_round` builds
  part + (S − C) with the axis r in front of the face. Errors: slot sides shorter than r past
  the end; tapered or drafted slot sides (slot-end wording). Hints name the slot-end use.
- Numbers: through slot end 6400 + 160 − 40π, both ends 6400 + 2·(160 − 40π), vertical slot
  end 7680 − 20π, all analytic, within 1e-9 / 1e-6.
- Known limits: drafted slot sides are refused; cylindrical end neighbours (window through a
  tube wall) are refused (T092). A face with both a too-short rib pair and a facing pair (a
  rib top whose ends meet channel walls) is rounded as a slot end (fill above it between the
  walls): the same structure as a through-slot end, so it cannot be told apart by topology.
