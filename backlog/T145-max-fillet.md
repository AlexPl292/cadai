---
id: T145
title: max_fillet(edges) and the largest radius in fillet errors
status: ready
priority: 4
depends: []
---

## Goal
Users and agents guess fillet radii and retry (CadQuery #1067; `docs/research-complaints.md`,
opportunity 10). cadai can find the largest radius that works for a selection (bisection on the
kernel, with the deadline of T138 when it exists) and say it.

## Acceptance criteria
- `max_fillet(edges, tol=...)` returns the largest working radius (number), within the tolerance.
- A failed fillet error states "largest radius that works here: R≈x" when it can be found within
  a small time budget; otherwise it says it could not.
- Checks: box edge with a neighbouring face of width w → max radius = w (formula); slot end
  (full round) → half width; error text contains the radius. Existing fillet checks stay green.

## Research
(empty)

## Result
(empty)
