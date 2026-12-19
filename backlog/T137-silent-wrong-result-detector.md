---
id: T137
title: Detect silent wrong results of booleans, offsets and features
status: ready
priority: 1
depends: []
---

## Goal
The most common agent failure in public reports is geometry that is "valid" but wrong: a union
drops a part, a cut removes nothing, an offset returns its input, a result is empty (see
`docs/research-complaints.md`, opportunity 2: ModelRift thread-core loss with `valid=True`;
torno report: 9 of 16 agent failures silent). `BRepCheck_Analyzer` does not catch these.
cadai must turn them into clear errors (or warnings) so an agent never builds on a wrong part.

## Acceptance criteria
- After every boolean and feature, cheap invariants (volume from `BRepGProp`):
  - union: volume ≥ max(input volumes) − tol, and ≤ sum; no input fully lost unless contained;
  - cut: volume < input volume when the tool intersects the input bbox and overlaps it;
    volume unchanged → warning "the cut removed nothing" naming the tool and its location;
  - intersect: volume ≤ min(inputs);
  - offset/shell/fillet/chamfer/draft: result differs from the input (volume or face count);
  - empty or zero-volume result → error.
- Violations are errors with line/col and a hint, except "no effect", which is a warning in
  the observation (some no-op edits are legitimate). Decide and document per op in Research.
- Checks: reproducers from the cited issues where they can be rebuilt (expected volumes from
  formulas), plus synthetic cases (cut outside the part, union of a contained solid). Every
  existing golden eval stays green (no false alarms).

## Research
(empty)

## Result
(empty)
