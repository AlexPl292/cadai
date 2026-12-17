---
id: T017
title: 2D profiles and extrude
status: ready
priority: 7
depends: [T006]
---

## Goal
Sketch-based modelling: most ModelMania parts start from a profile that is extruded.
Split from the original T006.

## Acceptance criteria
- 2D profiles: rect, circle, polygon, polyline with arcs; on a plane (XY, XZ, YZ, offset) or on
  a selected planar face.
- Extrude: blind (distance), through all (cut), symmetric (both sides). Extrude can add to or
  cut from a part.
- Each feature has a golden eval part with oracle values.
- Invalid profiles (open polyline, self-intersecting, zero area) give a clear error, not a panic.

## Research

## Result
