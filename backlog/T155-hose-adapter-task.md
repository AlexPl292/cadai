---
id: T155
title: Bench task - M24×2 threaded hose adapter
status: done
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
- Fixed design (axis Z, mm): thread z 0–12, M24×2 right-hand, ISO basic profile (60° flanks,
  crest flat P/8 at Ø24, root flat P/4 at minor Ø = 24 − 5√3/4 ≈ 21.835), core cylinder at the
  minor Ø, thread cut flat at z 0 and 12 (no runout), start angle free. Hex z 12–20, 30 A/F,
  flats at y = ±15. Shank Ø11 z 20–45; barbs = cones Ø14 → Ø11 over 6, starting z 27/33/39.
  Channel Ø8 through. No chamfers or fillets: one exact answer.
- Start angle is free: a screw-invariant thread has the same section area at every z, so the
  volume does not depend on it; the crest (r 12) stays inside the hex, so the bbox does not.
- Formula: ridge per 12 mm = 12/P · 2π ∫ r·w(r) dr (r1..12), w = 3P/4 − 2 tan30 (r − r1)
  = 404.580 mm³; total = 11756.18275 mm³.
- Oracle (build123d 0.14): Frenet sweep of the ISO section along a helix, 0.2 into the core.
  Measured 11756.18608 mm³ (2.8e-7 rel. to the formula; the flanks are B-spline sweep
  approximations). bbox ±10√3 × ±15 × 0..45 (OCCT tolerance adds 1e-7). Faces BSPLINE 3,
  CONE 3, CYLINDER 10, PLANE 13.
- The blog's silent failure reproduces in the oracle: `Cylinder(r1, 12) + trimmed ridge` gives
  the core alone, valid=True (the ridge is lost). Fusing a long core with the untrimmed ridge
  and trimming after keeps it. A swept section with the wrong orientation (normal −Y) gives a
  negative-volume solid that a union also drops.
- Blog: 10 323 mm³ for its adapter. Ours is 11 756 mm³: the blog publishes no hex height,
  barb or shank dimensions, so our own fixed dimensions differ; not comparable beyond order.
- Oracle location: `bench/tasks/hose_adapter_m24/{oracle.py,expected.json}`, not
  `evals/parts/` (the golden suite needs a cadai `model.cad`; cadai has no helix until T141).
  The cadai side of the bench fails honestly until then.
- Limit: face types depend on the thread construction (a ruled or a swept thread gives other
  flank types), so a correct agent thread can miss the face-type flag. Volume and bbox catch a
  lost thread or core, but not stacked rings or a left-hand thread (same section, same volume
  per pitch); only the face-type flag sees those (ring flanks are cones).

## Result
- Bench task `bench/tasks/hose_adapter_m24` (prompt, reference, task-local oracle), in
  `order.txt` after `snapfit_box`; 18 tasks, 36 jobs.
- Oracle 11756.18608 mm³ vs formula 11756.18275 (2.8e-7 rel; ridge 404.58 mm³); bbox
  ±10√3 × ±15 × 0..45; faces BSPLINE 3, CONE 3, CYLINDER 10, PLANE 13.
- Checks: `hose_reference.rs` (formula, bbox, lost core / lost ridge fail the volume score with
  an unchanged bbox), `hose_adapter_runs_in_pairs` (fake agent), corpus tiers, job count.
- Blog 10 323 mm³ vs ours 11 756 mm³: different (unpublished) dimensions.
- The blog's silent union failure reproduces in build123d (see Research).
- Limits: cadai rows fail until T141 (no helix); face types depend on the flank construction;
  volume and bbox cannot tell a helix from stacked rings or a left-hand thread.
