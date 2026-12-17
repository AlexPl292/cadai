---
id: T003
title: Kernel v0 - primitives, transforms, booleans, metrics
status: ready
priority: 3
depends: [T001]
---

## Goal
The minimum kernel trait and OCCT implementation that the language layer needs first.

## Acceptance criteria
- `trait Kernel` with an OCCT implementation: box, cylinder, sphere, cone; translate, rotate; union, difference, intersection.
- Metrics: volume, area, bbox, face/edge/vertex counts, face counts by surface type, validity.
- Every operation validates its result; invalid → `Err` with a message naming the operation.
- Tests use analytic expected values (e.g. box minus through-cylinder volume) or oracle values with provenance.
- Negative tests: boolean of disjoint solids for difference keeps volume; zero-size primitive → `Err`.

## Research

## Result
