---
id: T152
title: Bench tasks after the ModelRift agent comparison (bracket, snap-fit box, threaded adapter)
status: ready
priority: 2
depends: []
---

## Goal
ModelRift (an OpenSCAD AI editor) published a small agent comparison, CadQuery vs OpenSCAD:
https://modelrift.com/blog/cadquery-vs-openscad/ . Three tasks, one Claude agent per cell.
They measured versions, tool errors, **silent wrong geometry** (5 and 4 cases), wall time and
tokens. These are realistic, agent-hard parts. Our bench has no thread and no snap-fit part.
Add the three tasks to `bench/tasks/` so cadai and build123d run them in pairs.

## Acceptance criteria
- Three tasks: `l_bracket_countersunk` (L-bracket, countersunk holes 90°),
  `snapfit_box` (box and lid for a 50 × 26 mm PCB, snap-fit), `hose_adapter_m24`
  (M24×2 threaded hose adapter).
- Write each prompt in our own words from the blog's description. Do not copy their text or
  their STL files: the page states no license. Fix every dimension that the blog leaves open,
  and write it down in the prompt, so that one exact answer exists.
- Reference values (volume, bbox, and the checks that catch silent errors: e.g. the thread
  core is present, the lid fits the box) come from the oracle (`oracle/`, build123d) or from
  a formula, with the provenance next to each value. Cross-check with the blog's numbers where
  they exist (box 54.8 × 30.8 × 25.0 mm; thread solid 10 323 mm³) and note any difference.
- `bench/tasks/order.txt` and the harness run them with a fake agent command in the checks.
- If cadai cannot model a thread yet, the task stays in the bench and fails honestly; T141
  adds the feature.

## Research
(empty)

## Result
(empty)
