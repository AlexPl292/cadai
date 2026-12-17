---
id: T054
title: Draft angle on selected faces
status: ready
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
Filled in phase 2. Start points: OCCT `BRepOffsetAPI_DraftAngle` (`Add(face, direction, angle,
neutral_plane)`, then `Build`, check `AddDone`/`ProblematicShape`); build123d `draft()` in
`operations_part.py`; how `shell` in `crates/cad-kernel` maps selected faces to OCCT faces.

## Result
Filled when closing.
