---
id: T092
title: Full round with cylindrical end faces
status: ready
priority: 3
depends: [T091]
---

## Goal
`full_round` needs the face's other neighbours (the ends along its length) to be planar: it
clips its construction by their planes. A window cut through a tube wall has its end face
between the inner and outer tube cylinders, so the full round of the window end is rejected
even with concave support (T091). ModelMania 2015 Phase 1: a Ø60/Ø50 ring, 10 high windows
over 90° through the wall, "6X FULL ROUND" on the window ends. The same holds for a rib that
ends at a round boss (convex case). Found in the Plan of 2026-12-18.

## Acceptance criteria
- `full_round` accepts end neighbours that are cylinders (convex or concave walls): the round
  ends on those cylinder surfaces, not on planes through their edges. Planar ends work as
  before. Other end surface types give an error that names the face.
- Ring window: `ring = cylinder(30, 20) - cylinder(25, 20)`,
  `win = revolve(rect(7, 10, plane=XZ).move(24, 0, 5), 90).rotate(-45)`, `w = ring - win`,
  full round of the end face at −45° (one statement): added volume
  = ∫₀⁵ (10 − 2·√(25 − (5 − u)²)) · (√(900 − u²) − √(625 − u²)) du (u = distance from the end
  plane; the integrand is the round's fill height times the chord between the two cylinders).
  Expected volume = V(w) + that integral, evaluated by adaptive quadrature to 1e-12 and
  cross-checked by the oracle (build123d: window with the end built as prism ∩ ring plus a
  cylinder of radius 5); within 1e-6 relative. Provenance next to the value.
- Rib ending at a round boss (convex, end neighbour a cylinder): valid result, volume equal
  to the oracle within 1e-6 relative.
- A full round whose end neighbour is a cone or a spline face: error naming the face and the
  surface type; not a panic.
