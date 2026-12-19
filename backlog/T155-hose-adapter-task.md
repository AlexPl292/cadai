---
id: T155
title: Bench task - M24×2 threaded hose adapter
status: ready
priority: 2
depends: []
---

## Goal
ModelRift's agent comparison (https://modelrift.com/blog/cadquery-vs-openscad/) found that a
CadQuery union silently dropped the thread core of an M24×2 adapter (7065 mm³ instead of
10 323 mm³, still `valid=True`). Our bench has no thread. Add `hose_adapter_m24` so cadai and
build123d run it in pairs; the volume check catches a lost core.

## Acceptance criteria
- Task `hose_adapter_m24` in `bench/tasks/` and `order.txt`: M24×2 external helical thread
  12 mm long (no stacked rings), hex flange 30 across flats, 25 mm barb with three barbs for a
  12 mm ID hose, 8 mm through channel. Our own words, no blog text or STL; thread profile
  (ISO basic profile or a stated simplification), chamfers and every open dimension fixed in
  the prompt so one exact answer exists.
- Reference volume, bbox and face types from the oracle (build123d) with provenance; the
  thread volume cross-checked with a profile formula. Compare with the blog's 10 323 mm³ and
  note the difference.
- The harness runs the task with the fake agent in the checks.
- If cadai cannot model a thread yet, the task stays in the bench and fails honestly; T141
  adds the feature.

## Research
(empty)

## Result
(empty)
