---
id: T020
title: Sketch on a selected planar face
status: in-progress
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

## Result
