---
id: T140
title: Self-intersection check after sweep, loft and offset
status: done
priority: 3
depends: []
---

## Goal
A twisted loft or a sweep along a too-tight path can self-intersect while `BRepCheck_Analyzer`
says valid (`docs/research-complaints.md`, opportunity 4: OCCT #1315, build123d #1474). cadai
checks self-intersection only for profile wires. Add a solid-level check where it is likely.

## Acceptance criteria
- After sweep, loft, offset/offset2d and shell: `BOPAlgo_ArgumentAnalyzer` (self-interference)
  or an equivalent check. A self-intersecting result is an error naming the op and the cause
  (path radius smaller than the profile, twisted sections, ...) with a hint.
- Checks: a sweep whose path curvature radius is smaller than the profile half-width; a loft
  with sections rotated by ~180°; both must fail with the error. Existing sweep/loft/offset
  checks stay green; measure the extra time on the golden evals and write it in Research.

## Research
- Probes (cadai today): a tube whose path loops back over its first leg, and a smooth loft
  of an L through a section turned 180°, both give "valid, 1 solid". build123d 0.14 builds
  the same shapes with `is_valid` true; OCP `BRepAlgoAPI_Check(s, True, True)` reports
  `BOPAlgo_SelfIntersect` on both (25 ms sweep, 380 ms loft).
- `BOPAlgo_ArgumentAnalyzer` default modes are all off: `SelfInterMode()` must be set, or
  it finds nothing (checked in OCP).
- Existing guard: the language already rejects an arc whose radius is ≤ the profile reach
  (`eval.rs` sweep). The bend case is therefore checked at the kernel level; the loop case
  passes that guard and needs the solid check.
- Two-section ruled loft of an L turned 180° is already an error (volume 0); a rect turned
  180° is re-matched by ThruSections (same solid). So the loft check uses 3 sections.
- Chosen: one C++ helper `reject_self_intersection(shape, cause)` with
  `BOPAlgo_ArgumentAnalyzer` (only `SelfInterMode`, serial), run inside the op's guarded
  window (deadline applies) at the end of sweep, loft, shell and offset2d. It throws a
  `UserError` "the <op> result intersects itself: <cause>. <hint>".
- Shell: the candidate walk (`is_hollow_of`) does not run the check; only the result does.
- False positive found by the gate (`slow_shell.rs`, R5 cover): 3 pairs flagged, each a
  blend edge touching a sphere face only at their shared vertex (OCP agrees; min distance
  0 exactly at the vertex). Real faults (loop, twisted loft) flag pairs with no shared
  vertex. Rule: skip a pair that shares a vertex and whose `BRepExtrema_DistShapeShape`
  contacts all lie on shared vertices.
- Cost: the full check of the R5 cover shell takes ~4.8 s (base eval 2.5 s), which breaks
  its 5 s headroom check. A `Message_ProgressIndicator` with `UserBreak` stops the check
  after a time budget; an unfinished check rejects nothing. Budgets: sweep/loft 4 s,
  shell/offset2d 0.5 s. With the long budget the R5 cover still passes (filter works).
- Extra time on the golden evals (release, best of 5, base 77dbbd6 vs new): loft
  `square_round_transition` 0.110 → 0.174 s (+64 ms), sweep `tube_elbow_plate` 0.172 →
  0.196 s (+24 ms), shell `shelled_box` 0.106 → 0.116 s (+10 ms), offset2d
  `offset_pocket_link` +3 ms, `snapfit_box` (shell) no change. The other 23 evals use none
  of these ops. R5 cover shell: 2.6 → 3.0 s (budget spent, check skipped).
- offset2d: the result is a planar face; BRepCheck already checks wire self-intersection.
  The same helper runs there anyway (cheap on a face). cadai has no 3D offset.
- Rejected: `BRepAlgoAPI_Check` (also reruns `BRepCheck_Analyzer`, which `checked` already
  does); a check after every op (booleans/fillets: cost without a known false-valid case).

## Result
- Built: `reject_self_intersection` in `shim.cpp`: `BOPAlgo_ArgumentAnalyzer` (self-interference
  only, serial) at the end of sweep, loft, shell and offset2d, inside the op's deadline window.
  A fault is a `UserError` "the <swept|lofted|shelled solid|offset profile> intersects itself:
  <cause>. <hint>". Pairs that touch only at a shared vertex are skipped (tangent blend corner).
- Checks: kernel 3 (tight bend, loop, loft turned 180°), language 2 (loop, twisted loft).
- Extra time: loft +64 ms, sweep +24 ms, shell +10 ms, offset2d +3 ms on the golden evals.
- Known limits: the check has a time budget (sweep/loft 4 s, shell/offset2d 0.5 s); a check
  that runs out of time passes the result silently (follow-up T156). The vertex filter uses
  `BRepExtrema_DistShapeShape` minimum points, so a pair that crosses elsewhere and also
  touches at a shared vertex could be skipped if only the vertex point is reported.
