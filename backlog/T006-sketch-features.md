---
id: T006
title: Sketch-based features - extrude, revolve, fillet, chamfer, shell, hole
status: ready
priority: 7
depends: [T005, T007]
---

## Goal
The core mechanical CAD features, driven from the language.

## Acceptance criteria
- 2D profiles: rect, circle, polygon, polyline with arcs; on a plane or on a selected face.
- Features: extrude (blind, through, symmetric), revolve, fillet, chamfer, shell, hole.
- Each feature has a golden eval part with oracle values.
- Failure of fillet/shell gives a clear error naming the feature and the selected edges, and the document rolls back.
- May be split into several tasks in phase 2.

## Research

## Result
