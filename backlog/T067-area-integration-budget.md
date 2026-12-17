---
id: T067
title: Surface area never hangs on fillet blend faces
status: in-progress
priority: 3
depends: []
---

## Goal
`metrics.area` (precise area, T064) can run for minutes or forever. The cause is in
`crates/cad-kernel/cpp/shim.cpp` `face_area_precise`: nested adaptive Gauss-Kronrod with a
relative target 1e-12 and `kMaxDepth = 30`, but no budget on the total work. On a face whose
integrand is not smooth enough to reach 1e-12 (e.g. a fillet blend next to a near-full-round
fillet), the recursion splits toward 2^30 pieces, and the inner integral runs again for every
outer point. Found in the Plan of 2026-12-18 while modelling a ModelMania part: `cad eval`
ran 10 minutes with no output; `sample` showed all time in `face_area_precise`.

Reproducer (generic part, not a benchmark solution); `cad eval` does not finish in 120 s:

```
base = box(60, 30, 5)
rib = extrude(polygon([[5, 5], [56, 22], [56, 5]], plane=XZ), 4, symmetric=true).move(0, 15, 0)
b = base + rib + cylinder(10, 20).move(60, 15, 5)
rt = b.fillet(b.edges(created_by=rib, min_length=40, min_z=6), 1.999)
result = rt.fillet(rt.edges(created_by=rib) - rt.edges(created_by=rt), 2)
```

## Acceptance criteria
- `cad eval` of the reproducer finishes in under 10 s (debug build) with a valid part.
- Its area agrees with an independent value to 1e-6 relative: the oracle (`oracle/`,
  build123d `SurfaceProperties` with a converged eps, or `oracle/measure.py` with the same
  budget), with the provenance next to the value.
- Area integration has a bounded work budget (a cap on integrand evaluations or subintervals
  per face). When the budget is hit, the result is still the best estimate (no error, no
  panic); the code documents the bound.
- The 24 golden evals keep their expected values; `spline_emboss_plate` stays within 1e-7 of
  5860 + 3·L (T064 check stays green). Eval time of the golden set does not grow by more
  than 20 %.
- `oracle/measure.py` gets the same budget, and `cd oracle && uv run pytest` stays green.

## Research

## Result
