---
id: T090
title: Shell error at a tangent contact gives a way out that fits the contact
status: ready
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
- `plate = box(60, 40, 20)`, `boss = cylinder(10, 30).move(50, 20, 20)`, `j = plate + boss`,
  `s = j.shell(j.faces("<Z"), 2)`: if the shell fails at the contact (60, 20, 20), the hint
  contains `.move(-0.001, 0, 0)` and not `.move(0, 0, -0.001)`. Research must first check
  that this shell fails at the contact; if not, find a shell reproducer with an XY-normal
  contact (verify with `cad eval`) and write it here.
- Every check in `crates/cad-lang/tests/tangent_contact.rs` stays green unchanged (the
  ±Z contact keeps `.move(0, 0, -0.001)` and the cavity-cut hint).

## Research

## Result
