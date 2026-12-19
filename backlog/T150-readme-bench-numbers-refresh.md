---
id: T150
title: README benchmark numbers stay true after a bench run
status: ready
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
(empty)

## Result
(empty)
