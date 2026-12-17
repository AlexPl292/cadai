---
id: T026
title: Score single-solid benchmark measurements
status: done
priority: 9
depends: [T009]
---

## Goal
Measure agent performance on the T009 corpus.

## Acceptance criteria
- Return separate validity, relative volume (1e-6), absolute bbox (1e-5 mm per coordinate) and exact face-type verdicts for typed single-solid measurements. Reject nonfinite coordinates, inverted boxes and nonpositive or nonfinite volumes.

## Research
Split 30 isolated sessions and reporting into T029. Both reference formats share volume, BBox and named surface counts. Use a shared typed input with caller-supplied solid validity. Golden Expected requires unrelated topology and area fields absent from primitive references. Use inclusive bounds as in score_phase to avoid subtraction error.

## Result
cad_evals::score_solid reports four independent verdicts with inclusive bounds. Three tests cover tolerances, invalid measurements and surface maps. Caller supplies validity and resolved measurements. Sessions remain in T029.
