---
id: T067
title: Surface area never hangs on fillet blend faces
status: done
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
- Diagnosis (oracle `measure.py` on the build123d copy, per face): one B-spline blend face
  hit 200000 rules; its mirror twin converged in 2801. Deep pieces had
  |K − G| ≈ 1.5e-12·|K| against a target 1e-12/2^depth: the outer integrand F(u, v) carries
  the inner integral's 1e-12 noise, and the halving target falls below it, so the outer
  integral splits to depth 30 (2^30 pieces, each with inner integrals).
- Chosen: local relative stop per piece (|K − G| ≤ rel·∫|f| on the piece); inner 1e-12,
  outer 1e-10 on non-analytic faces (1e-12 on u-free surfaces, where F has no noise); a
  per-face budget of 200000 Gauss-Kronrod rules, every rule charged; when it runs out,
  pieces keep their estimate. Same in `shim.cpp` and `measure.py`.
- Rejected: only a depth cap (2^depth still explodes with nesting); a global priority
  queue (QUADPACK QAG): more code, the same noise floor problem needs the same outer target.
- Oracle: `BRepGProp.SurfaceProperties_s` with eps 1e-9/1e-10/1e-11 converges (8e-12) on
  this part; it is independent of the Green's theorem code.
- Edge case: the STEP round trip moves the edges of a 0.002 wide sliver face; the STEP
  fixture and the in-memory part differ by 1.56e-6 in area, so each check uses the oracle
  value of its own shape.

## Result
- Built: bounded area integration (see Research) in `crates/cad-kernel/cpp/shim.cpp` and
  `oracle/measure.py`; test hook `OcctShape::area_with_budget` (FFI `area_with_budget`).
- Numbers: reproducer `cad eval` from > 10 min to 0.8 s (debug). STEP fixture area
  6543.438949542 vs oracle 6543.438949582 (6e-12). Budget 0 and 1000 stay within 1e-3.
  Golden evals: identical printed values, 0.71 s before and after.
- Known limit: the local relative target can still split to the budget where the outer
  integrand is near zero but its noise comes from a larger inner integral (review finding,
  not reproduced). The budget bounds the cost; precision there is the budget's estimate.
