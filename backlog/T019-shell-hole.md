---
id: T019
title: Shell and hole features
status: ready
priority: 7
depends: [T017]
---

## Goal
Hollow parts (shell) and standard holes (simple, counterbore, countersink) on a selected face.
Split from the original T006.

## Acceptance criteria
- `shell(part, open_faces, thickness)` with faces from the selectors; inward thickness.
- `hole(part, face, at, diameter, depth or through)`; counterbore and countersink variants.
- Each feature has a golden eval part with oracle values.
- Shell failure gives a clear error naming the feature and the selected faces; nothing is kept.

## Research

## Result
