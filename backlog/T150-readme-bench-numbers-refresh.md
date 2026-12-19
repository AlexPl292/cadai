---
id: T150
title: README benchmark numbers stay true after a bench run
status: done
priority: 2
depends: [T136]
---

## Goal
`README.md` quotes ratios and pass counts from `bench/results/advantage.json`, and the test
`benchmark_numbers_have_a_source` (`crates/cad-cli/tests/readme.rs`) fails when a number has no
source. `scripts/bench.sh` regenerates `advantage.json` after every run, so the next run can turn
the gate red with no code change. The README numbers must follow the report without a human.

## Acceptance criteria
- The README benchmark table and the numbers in the comparison section come from one generated
  block (e.g. between `<!-- bench:begin -->` / `<!-- bench:end -->`), written by the `advantage`
  binary from `advantage.json`; `bench.sh` regenerates it and commits it with `bench/results/`.
- A test: the block in `README.md` equals the generator output for the committed
  `advantage.json` (fixture run with known sums gives a known block).
- The bench fake-agent test (`evals/tests/bench_run.rs`) lists `README.md` among the files a run
  commits.
- A number check on a row checks the number of its own row (today a number may match anywhere in
  the source: swapping two ratios passes).

## Research
- Trigger: bench commit feedeaf regenerated `advantage.json`; `benchmark_numbers_have_a_source`
  is red on a clean tree ("54 pairs" is gone from the report).
- Chosen: `cad_evals::advantage::readme_block(report)` renders one block from the report JSON
  (`groups`, `runs`): run date range, a table per group (tasks, ModelMania, all: pairs, success
  per backend, input/output tokens, tool calls, wall ratios) and two verdict lines (who solves
  more, input-token ratio over all pairs). `splice_readme` replaces the text between
  `<!-- bench:begin` and `<!-- bench:end -->`; `check_readme` compares the README block with the
  generator output line by line. The `advantage` binary takes `--readme <path>`; `bench.sh` passes
  `--readme README.md` and commits `README.md` with `bench/results/`.
- The block sits in the Benchmark section. The comparison section keeps only static facts and
  numbers with their own cited source (T132 code size); its rows and honesty bullets point to
  the block for success and session cost. So no bench number lives outside the block.
- Row check: block equality with the generator makes every number belong to its own row; a test
  swaps two ratios in the README and expects `check_readme` to fail.
- Verdict wording follows the data (equal rate: "no measured win yet"; else who solves more),
  so a run that changes the result cannot leave a false sentence. The bold span stays in every
  variant (README text rule: 2-3 bold spans).
- Rejected: placeholders in the README (does not render); several blocks (criterion asks for
  one); keeping the hand-written numbers with a looser test (constitution rule 3).
- Edge cases: no `all`/`modelmania` group (rows omitted), null ratio (`–`), one run (date "on X"),
  missing markers (clear error naming the markers), turns (always 1 per session: omitted).

## Result
- Built: `readme_block`, `splice_readme`, `check_readme`, `write_readme` in
  `evals/src/advantage.rs`; `advantage <dir> --readme <path>`; `bench.sh` regenerates the block
  and commits `README.md` with `bench/results/`. The README block holds the run date range, a
  table (tasks, ModelMania, all) and two generated verdict lines; the comparison section links
  to it and holds no bench number of its own.
- Current block: 66 pairs, 70/78 for each backend ("no measured win yet"), input tokens 1.15.
- Checks: `evals/tests/readme_block.rs` (10), `bench_run.rs` (README in both commit lists, a
  hand edit stays out of the results commit).
- Known limits: a README with uncommitted edits is skipped by `bench.sh` (block stays stale until
  the next run on a clean tree, and the readme test then goes red); static honesty bullets are
  editorial and not generated.
