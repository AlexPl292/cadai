---
id: T092
title: Full round with cylindrical end faces
status: done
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

## Research
- Today `round_sides` refuses any non-planar neighbour; the slab S is clipped by the
  half-space of each end plane that holds the face.
- Chosen: a cylindrical end neighbour clips S by its solid cylinder: S ∩ cylinder when the
  face centre is inside it (outer tube wall), S − cylinder when outside (hole or tube bore,
  boss wall). The clip cylinder is long along its axis (as the plane half-spaces).
- Needs a point on the cylinder axis: `SubShape` has radius and axis direction only. Add
  `origin` (point on the axis of a cylinder, cone or circle; centre of a sphere) from the
  OCCT surface/curve location. Rejected: deriving it from edge ends and tangents (full
  circles are ambiguous).
- Cone, sphere, torus, spline end neighbours: error naming the face and its type, saying
  that ends must be planar or cylindrical.
- Ring window reproducer: the end face at −45° is `w.face(created_by=win, max_y=-10)`
  (centre (19.4454, −19.4454, 10)). V(w) = 5500π − 687.5π = 4812.5π (analytic); the
  integral (scipy `quad`, error 1.2e-13) = 53.7270428426264; V = 15172.641688243506. Oracle
  `crates/cad-lang/tests/oracle/full_round_window.py` with `measure.py`: 15172.641686457506
  (1.2e-10 relative).
- Rib at a boss: plate 60 × 40 × 5, boss `cylinder(10, 20)`, rib `box(30, 6, 10).move(5, -3,
  0)`. Oracle `full_round_boss.py`: 19694.61123842152. Analytic cross-check: 12000 + 2000π +
  ∫₋₃³ (7 + √(9 − y²))(35 − √(100 − y²)) dy = 19694.611238258592 (8e-12 relative).
- Negative: conical boss `cone(12, 8, 20)` in place of the boss.

## Result
- Built: kernel `SubShape.origin` (point on the axis of a cylinder, cone or circle; sphere
  centre). `full_round` accepts a cylindrical end neighbour whose axis is across the round
  and stays out of the replaced region: the slab is cut by the solid cylinder (∩ when the
  face is inside it, − when outside). A cylinder with its axis in that region (a hole in the
  face, a fillet at its end) and other surface types are errors naming the face and type.
- Numbers: ring window 4812.5π + 53.7270428426264 (analytic integral, oracle 1.2e-10); rib
  at a boss 19694.61123842152 (oracle, analytic 8e-12). Both within 1e-6.
- test-fix a0505dc: a T081 check asserted that a rib ending at a cylindrical boss is
  refused; it now uses a conical boss with the same text.
- Known limits: the face centre decides inside/outside a cylinder end; a cylinder end
  whose surface crosses the face interior is not detected beyond the axis test. Spline,
  cone, sphere, torus ends are refused.
