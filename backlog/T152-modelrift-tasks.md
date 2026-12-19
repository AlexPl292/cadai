---
id: T152
title: Bench task after the ModelRift agent comparison - countersunk L-bracket
status: done
priority: 2
depends: []
---

## Goal
ModelRift (an OpenSCAD AI editor) published a small agent comparison, CadQuery vs OpenSCAD:
https://modelrift.com/blog/cadquery-vs-openscad/ . Three tasks, one Claude agent per cell.
They measured versions, tool errors, **silent wrong geometry** (5 and 4 cases), wall time and
tokens. These are realistic, agent-hard parts. Add them to `bench/tasks/` so cadai and
build123d run them in pairs. This task adds the first one, the countersunk L-bracket; the
snap-fit box is T154 and the threaded adapter is T155 (split 1 of this goal).

## Acceptance criteria
- Task `l_bracket_countersunk` (L-bracket, two 90° countersunk holes, two plain holes,
  gussets, inside and corner fillets) in `bench/tasks/` and `bench/tasks/order.txt`.
- The prompt is in our own words from the blog's description. No text or STL from the blog
  (the page states no license). Every dimension the blog leaves open is fixed in the prompt,
  so one exact answer exists.
- Reference values (volume, bbox, face types) come from the oracle (`oracle/`, build123d),
  cross-checked with a formula; the provenance is next to the value.
- The harness runs the task in pairs with the fake agent in the checks.
- A golden eval `evals/parts/l_bracket_countersunk` (cadai model vs the oracle) shows that
  cadai can build the part.

## Research
- Blog T1 (read 2026-12-19): two 4 mm plates at 90°, two triangular gussets, two countersunk
  holes (90°, head Ø9), two plain holes, R3 on the four outer corners, R4 inside corner,
  printable without supports. No other dimensions; no prompt text published. Both tools gave
  0 silent errors there; CadQuery lost a third of its run to a fillet that could not fit.
- Fixed dimensions: shelf 60 × 40 × 4, wall 4 × 40 × 60, gussets flush with the sides
  (triangle (4,4) (34,4) (4,34)), countersunk Ø4.5 holes in the wall plate (sink Ø9 on the
  shelf side), plain Ø4 holes in the shelf plate. "Outer corners" is read as the four free
  plate corners (edges along the plate thickness): a 3 mm fillet fits there.
- One exact answer: each gusset fills the inside corner in its slab, so the R4 fillet is the
  same whether it is made before or after the gussets.
- Oracle 21 915.782131631688 mm³ = formula 22528 − 194.875π (match to 1e-12); faces
  PLANE 12, CYLINDER 9, CONE 2.
- Printable without supports: not scored (no orientation in the reference); dropped.
- Rejected: the blog's three tasks in one iteration (oracle models for a helical thread and a
  two-part enclosure need their own research; rule 7).

## Result
- Bench task `bench/tasks/l_bracket_countersunk` (prompt, oracle link), in `order.txt` before
  `speaker-wall-mount` (tier with `face_sketch_block`, `hole_plate`); 16 tasks, 32 jobs.
- Golden eval `evals/parts/l_bracket_countersunk`: oracle 21 915.782 mm³ (= 22528 − 194.875π),
  PLANE 12 / CYLINDER 9 / CONE 2, 61 edges; the cadai model (7 statements, `hole` with
  `csk_diameter`, `edges(concave=true)` for the inside corner) matches on the first eval.
- Fake-agent pair run `countersunk_bracket_runs_in_pairs` in `bench_run.rs`.
- Limits: support-free printing is not scored. The first model's diff observation was 152
  tokens (budget 150); shorter statement names bring it under, so a 6-feature part sits at
  the observation budget.
- Split: T154 snap-fit box, T155 M24 hose adapter.
