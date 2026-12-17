---
id: T054
title: Draft angle on selected faces
status: done
priority: 3
depends: []
---

## Goal
ModelMania Phase 2 of 2024 ("ADD 5.0 DRAFT") and of 2025 ("ADD 5° DRAFT TO CUTOUTS") need a draft
feature: tilt selected faces by an angle about a neutral plane, as SOLIDWORKS Draft, build123d
`draft()` and FreeCAD PartDesign Draft do. cadai has no draft today, so an agent cannot model
either Phase 2. Both phases have official masses, so this feature unblocks two scored phases.

## Acceptance criteria
- New language feature `draft(part, faces, angle, neutral_plane)` (aliases: `taper`), also
  `part.faces(...).draft(angle, neutral_plane)` like `fillet`/`shell`. `faces` comes from the
  selectors; `angle` in degrees; `neutral_plane` is any plane value (`XY`, `XY.offset(5)`, a face
  plane `part.face("<Z").plane()`). Positive angle tilts the faces so the part gets smaller away
  from the neutral plane along its normal (a moulding draft); the spec states the sign rule.
- Golden eval part: a box 40 × 30 × 20 with its four side faces drafted 5° about its bottom
  face (XY). Expected volume and bbox from an analytic formula (frustum of a rectangular pyramid)
  and the oracle (build123d `draft`, or the same analytic formula if build123d lacks it). Provenance
  written next to the values.
- Golden eval part: a pocket (cutout) whose side walls get a 5° draft, as in the 2025 Phase 2
  drawing: the pocket gets wider toward its open face; volume from an analytic formula.
- The drafted faces get the statement name as tag (`created_by=<name>` selects them).
- The result passes `BRepCheck_Analyzer` and is one solid; an invalid result is an `Err`.
- Negative checks, each a clear error with line/col and a hint, nothing kept:
  angle 0 or |angle| >= 90; a face that is not planar or not ruled and cannot be drafted
  (the error says which face and what to try); a neutral plane parallel to a drafted face.
- `cad spec`, the GBNF grammar (if the grammar lists built-in names) and the modeling skill
  mention `draft`.

## Research
- Kernel op: `BRepOffsetAPI_DraftAngle` (TKOffset, already linked). Per face
  `Add(face, neutral.normal, angle_rad, gp_Pln(neutral), Flag=true)`, check `AddDone()` after
  each Add (`ProblematicShape()` names the failing face), then `Build()`. OCCT doc: "Direction
  indicates the side of NeutralPlane from which matter is removed if Angle is positive". Only
  planar, cylindrical and conical faces can be drafted; the taper propagates along tangent
  chains of such faces.
- Same call as build123d `Solid.draft(faces, neutral_plane, angle)` (direction = plane z_dir,
  Flag=True), so the oracle is build123d `draft()` on the same faces: counts and face types match.
- Sign rule (from the OCCT doc): pull direction = neutral plane normal; a positive angle removes
  matter on the normal side, so an outer wall leans in and a pocket wall leans out (pocket wider
  at its open face). With `XY` and side faces: the part gets smaller going up.
- Language: `draft(part, faces, angle, neutral_plane)`, aliases `taper`; selection receiver form
  like `shell`. `neutral_plane` is required (no silent default). Face plane works (`plane()` arg
  logic accepts a planar face selection).
- Checks before OCCT: angle finite and 0 < |angle| < 90; faces planar/cylinder/cone (error names
  the face type and the face, hint: draft side walls); a planar face parallel to the neutral plane
  is rejected (it has no hinge line).
- Tags: result faces from `Modified(f)` for every selected face and every face in
  `ConnectedFaces(f)` get the statement name, with their edges (as `shell`).
- Result check: valid (`checked`), exactly one solid.
- Analytic values: box a×b×h, sides drafted t = tan 5° about its bottom: A(z) = (a−2zt)(b−2zt)
  is quadratic, so the prismatoid formula V = h/6·(A(0) + 4A(h/2) + A(h)) is exact. Pocket
  floor-hinged: removed volume ∫₀ᵈ (w+2st)(l+2st) ds, same formula.
- Rejected: default neutral plane `XY` (hides the hinge choice; draft about the wrong plane
  gives a plausible but wrong mass); `Flag=false` (build123d uses true).

## Result
- Built: kernel `draft` (shim over `BRepOffsetAPI_DraftAngle`, `Flag=true`), language
  `draft(part, faces, angle, neutral_plane)` [taper] with the selection receiver form; spec and
  modeling skill document the sign rule.
- Golden parts: `drafted_box` V = 21631.9629, `drafted_pocket` V = 41552.3510 (build123d
  `draft()`, equal to the analytic prismatoid values). Evals 14/14.
- Checks: 13 in `crates/cad-lang/tests/draft.rs` (+5°, −5°, face plane, offset hinge, cylinder →
  cone, tags, bad angles at the argument, sphere face, parallel face, edges / other shape,
  missing plane, docs, failing face named by centre).
- Tags: OCCT `Modified()` misses drafted faces (wire correction after the draft); the shim
  follows `ModifiedShape()`, so drafted faces keep their earlier tags and get the statement name.
- Known limits: no per-face angles in one call (use two `draft` statements); no
  parting-line / step draft; a cylinder drafted about a plane that does not cut it fails with
  OCCT's message.
