---
id: T121
title: Oracle area does not spend its budget on noise-only edges
status: done
priority: 5
depends: []
---

## Goal
`oracle/measure.py` has the same Green's-theorem area as cadai before T113: an edge whose
pcurve is a constant-v spline, or an integrand that is only noise, spends the whole
200000-rule face budget, and the real edges then get one rule each. In cadai this made one
offset face 1.1e-5 off and a metrics call take 17 s (T113 Research). The oracle can give
slow or coarse expected areas on filleted or shelled parts.

## Acceptance criteria
- A part with such faces (the T113 R5 cover's shell, from cadai's STEP export as fixture,
  or a build123d part with the same face kind): `measure.py` area at the default budget
  equals the area at a 10× budget within 1e-10 relative, and finishes in 10 s.
- The fix is independent code in Python (constant-v edge skip and absolute floors as in
  T113, or another method); write the reason in Research.
- `cd oracle && uv run pytest` stays green; existing oracle values unchanged within their
  tolerances.

## Research
- Fixture: the 10 slowest faces of the T113 R5 cover shell (cadai STEP export, faces 13,
  30, 39, 43, 44, 45, 50, 51, 52, 54 as a compound; gzip, 103 kB). The whole part STEP is
  1.3 MB and its other faces take ≈ 1 s each at most. Base: 28 s, area 844.1224824;
  small offset faces off by up to 7e-3 (1.7510 vs 1.7639).
- Ported from T113 (cadai `shim.cpp`), as Python: (a) skip an edge whose pcurve's v
  extent (2D bounding box) is at most 1e-10 of the face's v range; (b) absolute floors
  next to the relative targets: inner 1e-12 × mean |S_u × S_v| (5 × 5 grid) per unit u,
  outer target × that mean × UV-box area per edge.
- (a)+(b) alone: 4.5 s, one face (1.7510) still spends the budget. Cause: one inner
  integral at the face's collapsed row near u = 0: |S_u × S_v| of the offset surface has
  evaluation noise ≈ 3e-11 per unit (≈ 1e-10 of its size); the Kronrod–Gauss difference
  stays ≈ noise × width at any depth, above the 1e-12 floor.
- Added (c), not in cadai: from depth 10 on, one adaptive integral splits at most 64
  pieces per depth; a further piece that misses its target keeps its estimate. A kink,
  jump or singularity at a point makes only ≈ 3 pieces per depth miss; noise makes
  every piece of a region miss, so the count doubles per depth. The fixture's offset
  faces need up to 26 per depth (cap 16 moved face 7 by 6e-6 from the base value).
  Result: 1.9 s, area 844.1466841845, the same at a 10× budget.
- Rejected for (c) (both tried, review finding 1): "a split that does not lower the
  error estimate ends the piece" and "3 splits in a row where both halves miss": an
  interior √|x − x₀| or |x − x₀|^0.3 makes both by chance (2.4e-7 and 1.9e-6 relative
  vs 8e-16 and 8e-14 on the base). With the cap: equal to the base on 2000 random x₀ each
  (also log|x − x₀|: 3.5e-10, as the base).
- Known limit (review finding 3, same as cadai T113): the outer floor scales with the UV
  box, not the face's own area, so a face covering a fraction p of its UV box may err by
  about 1e-10 / p relative per edge.
- Known limit of (c) (review 2, finding 1): the cap counts per depth over one C2
  interval, so many features there also pass it: |sin(40πx)| 6.6e-12, 70 interior
  √ points 5.3e-9, 2 + sin(30000x) 3.1e-10 (base ≈ 1e-15). Face integrands are split at
  C2 breaks, so this needs a surface with dozens of kinks inside one C2 interval.
- Rejected: a larger inner floor (1e-10 × scale is just at the measured noise, no margin;
  1e-11 still spends the budget); a smaller budget (keeps the coarse estimates).
- Reference check: OCCT GK `SurfaceProperties` does not converge on these faces: eps
  1e-9 / 1e-10 / 1e-11 / 1e-12 give 844.14461 / 844.14559 / 844.14559 / 844.14648,
  moving toward 844.14668. Per face, BRepMesh areas side with the new values on the
  faces where GK is off (face 8: GK 2.99415 → 2.99459 with eps, mesh 2.99476, new
  2.99480). The first cross-check (GK eps 1e-9, 1e-6) was therefore wrong; test-fix
  uses GK eps 1e-12 with 1e-5 (above GK's spread, far below the smallest face, 2e-3).
- Existing oracle values: old vs new `measure.py` on the 47 oracle scripts of the repo
  (`evals/parts/*/oracle.py`, `crates/*/tests/oracle/*.py`; not the speaker skeleton,
  whose check uses only the volume, which this task does not touch): 45 areas equal within
  2.9e-14 relative (largest: `full_round_window.py`); `hub_corner_nudged.py` and
  `shell_cover_base.py` need a STEP input and fail the same in both.

## Result
- `measure.py` area: constant-v edge skip, absolute floors (as cadai T113), and a cap of
  64 deep splits per depth per integral (stops evaluation noise, keeps point
  singularities at base precision).
- Fixture (10 noisy faces of the R5 cover): 28 s → 1.9 s; 844.12248 → 844.14668, the
  same at a 10× budget; OCCT GK eps 1e-12 844.14648. One face was 7e-3 off before.
- Existing oracle areas: 45 scripts move ≤ 2.9e-14 relative; volumes untouched.
- Limits: outer floor scales with the UV box (as cadai); dozens of kinks in one C2
  interval get ≈ 1e-11 to 1e-9, not 1e-12.
- cadai's `shim.cpp` has no cap (c); its T113 checks pass without it, so no task.
