---
id: T159
title: Rim fillet across a 2°, 4° or 15° kink (loose edge, no result)
status: ready
priority: 4
depends: [T134]
touches: [occt]
---

## Goal
T134 patched OCCT's ChFi3d two-stripe corners (patch 0002): the T125 pocket rim now rounds
at a 0°, 7° and 10° kink, valid and mirror-symmetric. The same reproducer still fails at
other kink angles, on stock and patched OCCT alike (C++ reproducer of T134,
`BRepFilletAPI_MakeFillet`, r = 2, one rim of 6 edges):
- 2°: valid, largest tolerance 0.0733 on both sides; the sides differ by 1.1 mm³.
- 4°: valid, largest tolerance 0.1466 on both sides; the sides differ by 2.2 mm³.
- 15°: `IsDone` false on both sides.
Find the cause in ChFi3d with the T134 debug path (getenv-gated prints in a scratch copy of
`third_party/occt/src`) and fix it in a new patch of the queue.

## Acceptance criteria
- The T125 reproducer (`model(taper, rounded)` in `crates/cad-lang/tests/rim_kink_fillet.rs`;
  `rim_arc_end_fillet.rs` has the 7° model) at 2°, 4° and 15° gives a valid solid with largest tolerance ≤ 1e-3 for one rim
  and for both rims, on the patched build.
- Volumes within 1e-6 relative of the oracle (OCP 8.0.1 on cadai's STEP of `p`, on a side
  where stock OCCT takes the exact path, or another independent source); if the oracle has
  no exact side for an angle, write that in Research and use mirror symmetry plus the
  validity checks.
- On the patched build no check covers T127's kink diagnosis (its 7° error checks skip
  there). While 15° still fails on the patched build, add a 15° check of the diagnosis
  that runs there.
- No regression on the patched build: `CADAI_OCCT=local scripts/gate.sh` green.
- If the fix is not found within the fix budget: blocked with what was learned.

## Research
(empty)

## Result
(empty)
