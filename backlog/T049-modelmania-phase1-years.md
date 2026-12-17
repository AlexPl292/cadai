---
id: T049
title: Benchmark ModelMania years with only Phase 1 scorable
status: ready
priority: 9
depends: [T048]
---

## Goal
`scripts/bench.sh` runs only ModelMania years with `status: complete` (both phases have an official mass). Years whose manifest has `benchmark_ready.phase1: true` but no Phase 2 answer (2009, 2010, 2011, 2013, 2019, 2022 on 2026-12-17) never run. The scoring and publication shape (`mania_inputs::score_session`, `summarize`, `passed: [bool; 2]`, `bin/mania_failures`) assumes two scored phases.

## Acceptance criteria
- `bench_run` runs every year with at least one `benchmark_ready` phase. A year without a Phase 2 answer runs Phase 1 only.
- An unscored phase is `null` in `passed` and is not counted in `phaseN A/B`; `mania_failures` lists only scored phases that failed.
- Existing complete-year results and their tests stay unchanged.
- Test with the fake agent (`BENCH_AGENT=fake`) on a synthetic manifest with one complete year and one Phase-1-only year; expected masses are analytic (density × volume).

## Research

## Result
