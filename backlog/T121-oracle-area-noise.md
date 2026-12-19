---
id: T121
title: Oracle area does not spend its budget on noise-only edges
status: in-progress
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
Filled in phase 2.

## Result
Filled when closing.
