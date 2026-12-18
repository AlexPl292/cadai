---
id: T089
title: Tangent contact hint that fits the contact (radius nudge for round-in-round contacts)
status: done
priority: 3
depends: []
---

## Goal
A fillet that runs into a tangent contact fails at every radius. The error names the contact
and always hints `.move(0, 0, -0.001)` on the boss. That hint fits only a contact with a face
that faces ±Z. Found in a dry run of ModelMania 2014 Phase 2: a rounded-triangle hub (hull of
three R18 circles on a Ø48 bolt circle) stands on a Ø84 plate. Each hub corner touches the
plate rim from inside (24 + 18 = 42), so there are three contacts with three different normals
in the XY plane. The R3 fillet of the hub foot fails. A Z move does not remove these contacts:
it makes the hub float off the plate ("separate solids" error). No single move removes three
contacts with different normals. A radius nudge works: hub corners R17.999, or plate R42.001.
A second reproducer: a boss tangent to a side wall (normal +X). The Z move keeps the contact;
only a move along X removes it.

## Acceptance criteria
Reproducer A (the last statement fails today with the `.move(0, 0, -0.001)` hint):
```
c1 = [0, 24]
c2 = [24 * cos(210), 24 * sin(210)]
c3 = [24 * cos(330), 24 * sin(330)]
tri = hull([circle(18, at=c1), circle(18, at=c2), circle(18, at=c3)])
hub = extrude(tri, 20)
plate = hub + cylinder(42, 3).move(0, 0, 20)
foot = plate.edges(min_z=19.9, max_z=20.1, created_by=hub)
f = plate.fillet(foot, 3)
```
- `f` is an error at `fillet` that still names the three contacts ("tangent contact at"), at
  (0, 42, 20), (±36.3731, -21, 20) within 0.01.
- The hint does not contain `.move(0, 0, -0.001)`. It names a radius change of 0.001 on a
  touching round face: the text contains `17.999` or `42.001`.
- Both radius ways work: with `circle(17.999, ...)` for the three hub circles, and separately
  with `cylinder(42.001, 3)`, `f` is a valid solid. Volumes equal the build123d oracle
  (`oracle/measure.py`) within 1e-6 relative; write the oracle script and values.
- Reproducer B: `plate = box(60, 40, 20)`, `boss = cylinder(10, 30).move(50, 20, 20)`,
  `j = plate + boss`, `f = j.fillet(j.edges(created_by=boss, max_z=20.1), 2)`. The error names
  the contact (60, 20, 20). The hint gives a move along X (contains `.move(-0.001, 0, 0)`), not
  along Z. With the boss moved as the hint says, the error (if any) no longer names a tangent
  contact.
- No regression: every existing check in `crates/cad-lang/tests/tangent_contact.rs` and
  `contact_by_earlier_fillet.rs` stays green unchanged (a contact with a ±Z plane keeps the
  `.move(0, 0, -0.001)` hint).

## Research
Seen in the dry run (cadai): hub corners 17.999 → valid, 60081.0 mm³ with the whole Phase 2
model; plate 42.001 → valid. Hub corners 18.001 / 18.01 → fillet still fails (the hub then
sticks out past the rim). Boss at x = 49.999 → no contact named (generic failure, the 0.001
gap is too small for R2); x = 49 and 47.9 → valid. Start: `Kernel::tangent_contacts` gives
only points; the hint needs the two faces (type, radius, normal) at each contact.
Chosen: extend `tangent_contacts` (one OCCT pass) instead of a second query. Rejected: one
generic "change a size by 0.001" hint (no direction; the agent can still pick the wrong way).

## Result
- `Kernel::tangent_contacts` returns `TangentContact { point, normal, surfaces }`; surfaces
  are plane, convex/concave cylinder (radius), or other. At a vertex the touching pair is
  ranked: plane + cylinder, two cylinders, other curved, two planes (a contact splits a plane
  face into pieces that meet at the point; those are not what touches).
- Fillet/chamfer hint (`contact_way_out`): one plane normal → `.move(-0.001 n)`; all
  contacts between two cylinders → radius change of 0.001 (two convex: smaller shrinks or
  larger grows; boss on a hole wall: either shrinks); else one way per contact.
- Checks: 5 + 2 review checks in `tests/tangent_contact_hint.rs`; oracle
  `tests/oracle/hub_corner_nudged.py`: 97201.03782812261 (hub R17.999), 97206.5936276828
  (plate R42.001); cadai within 1e-6.
- Limits: shell at a contact still hints `.move(0, 0, -0.001)` → T090. Two hole walls that
  touch get the generic per-contact text. Contacts with cones/tori are "other".
