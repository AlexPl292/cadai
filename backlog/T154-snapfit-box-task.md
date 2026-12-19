---
id: T154
title: Bench task - snap-fit box and lid for a 50 × 26 mm PCB
status: ready
priority: 2
depends: []
---

## Goal
ModelRift's agent comparison (https://modelrift.com/blog/cadquery-vs-openscad/) found the most
silent wrong geometry on a two-part snap-fit enclosure: deleted posts, misplaced slots, a
certified-clean export with non-manifold edges. Our bench has no two-part task. Add
`snapfit_box` so cadai and build123d run it in pairs and the scoring catches those errors.

## Acceptance criteria
- Task `snapfit_box` in `bench/tasks/` and `order.txt`: box and separate lid for a 50 × 26 mm
  PCB; walls 2, cavity clearance 0.4 per side, four M2 posts, a 9.5 × 3.5 USB-C cutout, a lid
  lip at 0.2 clearance, snap fits, five vent slots. Our own words, no blog text or STL; every
  open dimension fixed in the prompt so one exact answer exists.
- The prompt names one output file per part (like `speaker-wall-mount`), and the host scores
  each part: volume, bbox, face types against the oracle (build123d) with provenance, cross-
  checked with a formula where one exists.
- A check catches the blog's silent errors: a missing post or slot changes the scored volume,
  and the lid fits the box (lid lip inside the cavity with the stated clearance, no overlap:
  intersection volume 0 in the oracle's assembled position).
- Cross-check with the blog: box bbox 54.8 × 30.8 × 25.0 mm; note any difference.
- The harness runs the task with the fake agent in the checks.

## Research
(empty)

## Result
(empty)
