---
id: T049
title: Benchmark ModelMania years with only Phase 1 scorable
status: done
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
- Selection: a year runs when `status == "complete"` or any `benchmark_ready.phaseN` is true. A phase is scored when the year is complete or `benchmark_ready.phaseN` is true. Complete years keep both phases scored, so old fixtures without `benchmark_ready` keep working.
- New `mania_inputs::score_year` returns `[Option<bool>; 2]`. `score_session` (both phases required) stays for its existing callers and tests.
- An unscored phase is not measured: its report entry is `null`. Reason: a one-phase year (2022) has no `phase2` file, and a measurement error there must not mark the session as failed.
- Summary counts per phase: `phase1 a/n1, phase2 b/n2`, where `nN` counts the years that score phase N. Complete-only runs print the same line as before.
- Agent prompt: "Then, if the task has a Phase 2, edit ..." so one-phase years do not invent a Phase 2.
- Rejected: changing `score_session` to return options (breaks unchanged T033 tests); scoring Phase 2 years with a Phase-2-only answer (none exist; the rule above already handles it).
- Edge cases: `benchmark_ready.phase1` false but `phase2` true (Phase 2 scored alone); a partial year without `benchmark_ready` (not run).

## Result
- `mania_inputs::{scored, runnable, score_year, phase_summary}`. `prepare`, `summarize` and `bench_run` select runnable years; unscored phases are `null` in the report and in `passed`, and the summary counts them out.
- `mania_failures` reads `[Option<bool>; 2]` and lists only scored phases that failed.
- Real dataset: 10 years run now (2009, 2010, 2011, 2013, 2019, 2022 Phase 1 only; 2023–2026 both phases), up from 4. One limited autopilot run (`--limit 12`) covers 6 units, so a full rotation over tasks and years takes more runs.
- Checks: `bench_run::phase1_only_year_runs_and_scores_phase1` (fake agent, analytic 1 g), `mania_failures::unscored_phases_are_not_failures`, `mania_score::scored_phases_follow_readiness`.
- Known limits: Phase 2 drawings of the Phase-1-only years (all but 2022) still go to the agent, which may build Phase 2; that model is not measured.
