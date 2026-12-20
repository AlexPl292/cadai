---
id: T165
title: Advantage report and README block for cadai vs each competitor backend
status: ready
priority: 2
depends: [T160]
touches: [cad-evals, docs]
---

## Goal
The bench can run a third backend, `text-to-cad` (build123d plus its agent skills and `cad`
CLI). The advantage report (`cargo run -p cad-evals --bin advantage`, `bench/results/advantage.md`
and `.json`, the README benchmark block) compares only cadai with build123d and leaves
text-to-cad rows out. Beating text-to-cad is the stronger claim, so the report must show it.

## Acceptance criteria
- `advantage` reports cadai vs each other backend found in the results: success, input and
  output tokens, turns, tool calls, wall time, per unit and per group, with
  cadai / <backend> ratios. A pair is a unit that cadai and that backend ran in the same run.
- The existing cadai vs build123d numbers do not change for the same inputs.
- `advantage.json` keeps its cadai vs build123d fields where they are (readers and the README
  test), and adds the other backends in a new field.
- The README block shows one line per competitor.
- Checks on synthetic result files with three backends, including a unit that text-to-cad
  did not run (skipped for that pair only).

## Research
(empty)

## Result
(empty)
