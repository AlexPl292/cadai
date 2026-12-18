---
id: T090
title: Shell error at a tangent contact gives a way out that fits the contact
status: done
priority: 5
depends: []
---

## Goal
When `shell` fails at a tangent contact, the hint always says `.move(0, 0, -0.001)`. For a
contact whose shared normal lies in XY (a boss tangent to a side wall, hub corners touching a
plate rim) that move keeps the contact or splits the part. The fillet hint already picks the
way from the contact (move against a plane normal, or a radius change of 0.001 for two round
faces, in `contact_way_out` in `crates/cad-lang/src/eval.rs`). Found in review of the fillet
version (ModelMania 2014 Phase 2 dry run).

## Acceptance criteria
Rewritten in Research (see there): the first draft named `.move(-0.001, 0, 0)`, which does
not make a shell work; its reproducer (boss on top of the plate) has no contact.
- `plate = box(60, 40, 20)`, `boss = cylinder(10, 30).move(50, 20, 0)`, `j = plate + boss`,
  `s = j.shell(j.faces("<Z"), 2)`: the error names the contact (60, 20, 20); the hint
  contains `.move(-2.001, 0, 0)` (against the shared normal +X, by the wall plus 0.001) and
  not `.move(0, 0, -0.001)`.
- Following that hint (`boss` moved by `(-2.001, 0, 0)`) the shell works and its volume is
  11712 + (280 + 8/3)·π + 20·π² = 12797.415611436501 (analytic, see Research) within 1e-6
  relative.
- The T074 tube (top line on the top face, normal +Z, wall 3): the hint contains
  `.move(0, 0, -3.001)`; following it (tube axis at z = 13.999) the shell works and is valid.
- A contact without one shared plane normal (round in round) gets no move or radius change
  of 0.001 as a way out; the hint keeps the cavity cut.
- Every check in `crates/cad-lang/tests/tangent_contact.rs` stays green unchanged (it
  asserts that the shell hint contains `0.001` and `offset2d`).

## Research
- The first reproducer (`boss.move(50, 20, 20)`) sits on the plate top: no side contact, the
  shell works (`cad eval`). With the boss from z = 0 (`move(50, 20, 0)`) the cylinder touches
  the side x = 60 along z 0..20; the shell fails and names (60, 20, 20). Normal +X.
- A move of 0.001 does not help a shell (`cad eval`, base 7e94481):
  - XY boss: moves −0.001, −0.01, −0.1, −1, −1.999 and +0.001, +1 along X all fail; −2.001,
    −2.5, −3 work (12797.4 each). Threshold = the wall t = 2.
  - T074 tube (wall 3): axis z 16.999, 16.9, 14.5, 14.001 fail; 13.999, 13.5 work.
    Threshold = t = 3. Cause: the inner offset face of the plane meets the feature again
    (a new tangency or a sliver) until the feature is more than t off the plane.
  So the existing shell hint (`.move(0, 0, -0.001)`) is wrong for every shell contact, not
  only for XY normals. Way out: move against the shared normal by t + 0.001.
- Round in round (T089 hub, R18 corners in an R42 plate, plate 3 thick, wall 2): hub R17.999,
  R15.999, plate R42.001, R43, R44.001 all still fail (other causes). No verified way out:
  the hint gives none and keeps the cavity cut.
- Analytic volume of the moved XY case: the boss lies ≥ t inside the plate wall, so the
  result does not depend on its x. Solid 48000 + 1000π. Cavity: plate 56·36·18 = 36288, boss
  r8 from z 18 to 28 = 640π, plus the ring at the concave junction circle (r 10, z 20): square
  2×2 minus a quarter circle r2, area 4 − π, centroid 4/3/(4 − π) from the corner, Pappus
  2π(10(4 − π) − 4/3). Total 11712 + (280 + 8/3)π + 20π² = 12797.415611436501; `cad eval`
  shows 12797.4 (OCCT joins the inner offset with an arc there).
- Approach: in the shell error, get the full contacts (`tangent_contacts`), and when all are
  plane contacts with one shared normal n, hint `.move(-(t + 0.001) n)`; else no move.
  Keep the sentence that 0.001 is too small (the T074 check reads `0.001`).

## Result
- Shell error at a tangent contact: for plane contacts with one shared normal n the hint
  names `.move(-(t + 0.001) n)` on the touching feature; otherwise no move. The hint says that
  a 0.001 move or size change does not help a shell, and keeps the cavity cut.
- Shared helpers `same_normal`, `shared_plane_normal`, `move_by` (fillet hint unchanged).
- Checks 19e979b: 5 tests; 3 failed first for the expected reason, the 2 follow-the-hint
  checks pass by design (XY volume matches the analytic 12797.415611436501 within 1e-6).
- Review: no findings.
- Known limits: the move is verified only on two shapes (threshold exactly t on both). A
  move of t + 0.001 can push a feature through another face of a thin part. No way out is
  given for round-in-round contacts (none found).
