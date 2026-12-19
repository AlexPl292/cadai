---
id: T130
title: Advantage report - paired cadai vs build123d metrics per task
status: done
priority: 1
depends: []
---

## Goal
The owner's top priority: cadai must beat build123d for agents (see `docs/vision.md`,
"Competitive advantage"). Today no report shows the difference. Every published bench run
(`bench/results/<stamp>.json`, `modelmania-<stamp>.json`) has per-row tokens, turns and wall
time, but nothing compares them per task across runs.

## Acceptance criteria
- A host command (e.g. `cargo run -p cad-evals --bin advantage -- bench/results`) reads all
  published result files and writes `bench/results/advantage.md` and `advantage.json`:
  - per task/year-phase and in total: success rate, input tokens, output tokens, turns, wall
    time for each backend, and the cadai/build123d ratio;
  - only pairs where both backends ran in the same run are compared;
  - official and community ModelMania tiers counted apart.
- `scripts/bench.sh` regenerates the report after each run (still commits only `bench/results/`).
- `next-task` Plan step reads `advantage.md` first and prefers tasks for the worst ratios.
- Checks: fixture result files with known numbers → exact report values; a run with a missing
  backend is skipped; empty dir gives a clear message.
- No live agent session in the iteration (rule 9): fixtures only.

## Research
Input data (`bench/results/`, as published by `bench_run`):
- Task files `<stamp>.json` (stamp `YYYY-MM-DD` or `YYYY-MM-DD-HHMM`): a list of rows
  `{task, backend, valid, volume, bbox, face_types|orientation, turns, input_tokens,
  output_tokens, wall_ms, error}`. Pass = all score flags true (speaker mount: `orientation`
  instead of `face_types`, as `row_passed` in `bench.rs`). Usage error → null usage fields.
- ModelMania files `modelmania-<stamp>.json`: `{cadai|build123d: {years: {<year>: {passed:
  [p1, p2], tier: [t1, t2], wall_ms, report: {tokens, turns}}}}}`. `null` phase = unscored.
  Only the total `tokens` (input + output); older files (2026-12-18) have no `tier`. A usage
  error gives `turns: 0, tokens: 0`.
- Other files (`cursor.json`, the report itself) are ignored.

Chosen design:
- A pair = one unit (task, or ModelMania year) with both backends in the same file. A unit with
  one backend only is listed under `skipped`, never compared.
- Units: a task; a ModelMania year-phase (scored on both sides) with its tier. Session costs
  (tokens, turns, wall) belong to the year; each phase row shows the costs of its year's
  sessions, and group totals count every session pair once.
- Groups: `tasks`, `modelmania`, `modelmania official`, `modelmania community`,
  `modelmania untiered` (files before tiers), `all`. Only groups with pairs are listed.
- Per side: `passed`/`scored` and sums of `input_tokens`, `output_tokens`, `tokens`, `turns`,
  `wall_ms`. A cost metric sums only the pairs where both sides have it (old ModelMania files
  have no input/output split → those columns cover fewer pairs; `null` when no pair has it).
- Ratio = cadai / build123d (success: rate ratio; costs: sum ratio); `null` when the
  build123d value is 0 or missing.
- `advantage.md` lists the units worst first: success ratio ascending, then token ratio
  descending, then name.
- ModelMania reports also publish `input_tokens`/`output_tokens` from now on (the split is
  already in `Usage`), so new runs fill the input/output columns.
- Entry point: `advantage` bin in `cad-evals` (`cargo run -q -p cad-evals --bin advantage --
  bench/results`), logic in `cad_evals::advantage`. `scripts/bench.sh` runs it after each run
  (`BENCH_ADVANTAGE`, default next to `BENCH_BIN`), stdout stays the bench summary.
- Empty dir / no result files: error naming the dir and the expected file names.
- The existing bench_run test that lists the committed files gains `advantage.json` and
  `advantage.md` (a new criterion, not a loosened one).

Rejected:
- A `bench_run advantage` subcommand only: harder to find for the Plan step.
- Tier from the current manifest for old files: the manifest can differ from the run.
- Splitting session costs over phases: invents numbers.

## Result
- `advantage` bin + `cad_evals::advantage`: pairs per run, units per task / ModelMania
  year-phase with tier, groups `tasks`, `modelmania`, per tier, `all`; sums per side and
  cadai / build123d ratios; Markdown lists units worst first (a unit no backend solves sorts as
  a success tie). Missing backend → `skipped`; empty dir → error naming the expected files.
- `scripts/bench.sh` regenerates it after each run (`BENCH_ADVANTAGE`); ModelMania reports
  publish `input_tokens`/`output_tokens`. Plan step in `next-task` reads it first.
- Today's data (4 runs, 42 pairs): success equal (40/46 each); input tokens 1.19 (tasks),
  tokens 1.27 (ModelMania); wall 0.90 tasks, 1.08 ModelMania. Worst units: 2002 P1 (agent
  mistake, triaged), 2023 (2.7× tokens), 2025 (1.75×), task inputs ~1.5× on 4 simple parts.
- Limits: turns are always 1 (Claude `num_turns`), so the turns ratio carries nothing → T147.
  Old ModelMania files have no input/output split and no tier (`untiered` group).
