---
id: T018
title: Revolve a profile
status: ready
priority: 7
depends: [T017]
---

## Goal
Turned parts (shafts, bushings, pulleys) are made by revolving a profile. Split from the
original T006.

## Acceptance criteria
- `revolve(profile, axis, angle=360)` for the profiles of T017; partial angles; add or cut.
- Golden eval part with oracle values.
- A profile that crosses the axis gives a clear error, not an invalid solid.

## Research

## Result
