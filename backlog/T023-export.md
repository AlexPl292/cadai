---
id: T023
title: Export - STEP, STL, GLB
status: ready
priority: 8
depends: [T008]
---

## Goal
Real CAD output: the result part as STEP for CAD tools, STL/GLB for meshes and viewers.

## Acceptance criteria
- STEP export; re-import of the file gives the same volume, area, bbox and face/edge counts
  (round-trip test, relative tolerance 1e-6).
- STL export (binary); triangle count > 0, mesh bbox equals the part bbox within the mesh
  tolerance, mesh volume within 1 % of the part volume.
- GLB export: valid glTF 2.0 binary header, one mesh, same bbox check as STL.
- Export of a path in a missing directory is a clear error.

## Research

## Result
