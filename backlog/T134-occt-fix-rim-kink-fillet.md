---
id: T134
title: Patch OCCT ChFi3d for the rim fillet across an arc end (T125)
status: ready
priority: 4
depends: [T133]
---

## Goal
T125 is blocked: a pocket rim fillet that crosses the end of an arc face fails inside OCCT's
ChFi3d corner computation, where two stripes of one closed rim meet at a 7–15° convex kink.
T125's Result lists the next steps. With the local OCCT patch queue (T133), find and fix the
bug in OCCT itself.

## Acceptance criteria
- Reopen T125's checks (they are in T125's test commit; restore if removed) and make them pass
  with the patched OCCT. The patch lives in `third_party/occt/7.9.3/patches/` with a header
  that explains the bug and the fix. Note (T146): T125 has no test commit (it was blocked in
  research), so write its checks from its acceptance criteria. OCCT 8.0.2 shows the same
  fault, so the patch is needed there too if the default ever moves to 8.0.x.
- Debug path first: build with OCCT debug output for `ChFi3d_Builder::PerformIntersectionAtEnd`
  / `PerformOneCorner` and record where the wrong solution is chosen (Research).
- No regression: every fillet/chamfer check and all golden evals stay green with the patched
  build; the build123d oracle (unpatched OCCT) still gives the expected values.
- If the fix is not found within the fix budget, mark blocked with what was learned (rule 6);
  do not split again (rule 8).
- With the Homebrew OCCT the T125 checks may still fail: gate them on the patched build, and
  write that in the task Result.

## Research
(empty)

## Result
(empty)
