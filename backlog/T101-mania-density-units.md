---
id: T101
title: ModelMania scorer accepts every density unit in the manifest
status: in-progress
priority: 1
depends: []
---

## Goal
The first dated ModelMania run (`bench/results/modelmania-2026-12-18-1554.json`, years
2009-2011) scored 0/3 for both backends. Every row has the same error:
`phase1: expected density in kg/m^3, got "g/cm^3"`. The scorer (`mass_per_mm3` in
`evals/src/bench.rs`) accepts only `kg/m^3`, but the manifest records 2009, 2010, 2011,
2013 and 2019 in `g/cm^3` (the unit of their source). So these years can never pass, and the
run discards the measured volume. This is a harness defect, not an agent or engine result.

## Acceptance criteria
- Every year of `bench/modelmania/manifest.json` that has `material.density` gives a
  density in g/mm³ without error.
- `g/cm^3` converts with 1 g/cm³ = 1e-3 g/mm³ (analytic: 1 cm³ = 1000 mm³); 2009's 2.7 g/cm³
  is 2.7e-3 g/mm³. `kg/m^3` keeps 1 kg/m³ = 1e-6 g/mm³.
- An unknown unit (e.g. `lb/in^3`) is an error that names the unit and the accepted units.
- The manifest stays unchanged (its values carry their source).

## Research

## Result
