---
id: T014
title: ModelMania phase scoring
status: done
priority: 9
depends: [T008, T013, T025]
---

## Goal
Score a single phase independently of the agent backend.

## Acceptance criteria
- Given same-unit measured and official mass or volume, require a valid solid and inclusive relative tolerance of 0.5% or the supplied official fraction.
- Reject nonpositive or nonfinite measurements and references and negative or nonfinite tolerances with descriptive errors.

## Research
T013 has five scorable first phases but zero complete years. Split session orchestration and reporting into T027. Use cad-evals for both backends and accept normalized quantities since the manifest includes mass and volume. Avoid absolute subtraction at decimal boundaries by comparing rounded bounds.

## Result
cad_evals::score_phase checks validity and same-unit quantities with a default 0.5% band. Three tests passed. T027 owns unit normalization, sessions and reports.
