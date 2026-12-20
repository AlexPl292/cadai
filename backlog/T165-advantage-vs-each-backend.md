---
id: T165
title: Advantage report and README block for cadai vs each competitor backend
status: done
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
- Code: `evals/src/advantage.rs` pairs cadai with build123d only; T160 drops text-to-cad
  rows. `bench/results/` holds no text-to-cad data yet; ModelMania files key years by
  backend at the top level (`{"cadai": {"years"}, "build123d": {...}}`), so T164 will add
  `"text-to-cad"` there.
- Approach: read every backend of a unit, then build one pair report per competitor
  (cadai vs B) with the same `Tally` code. The build123d pair stays in the top-level
  `skipped`/`units`/`groups`; other backends go into `others: {<backend>: {skipped, units,
  groups}}`, sides keyed `cadai` and `<backend>`. A unit that cadai and B both lack is not
  part of that pair (a text-to-cad-only task is no build123d skip).
- Markdown: the build123d sections stay first and unchanged; one section per other backend
  follows (totals, units worst first, skipped).
- README: the build123d table and bullets stay; one bullet line per other backend over the
  `all` group (success counts, pairs, input/output tokens, tool calls, wall time ratios).
  Without other backends the block is unchanged, so the committed README stays valid.
- Rejected: one README table row per competitor with build123d in it too (duplicates the
  build123d `all` row and changes the committed block); a fixed list of known backends
  (the criterion says every backend found in the results).
- Edge cases: a row without a backend name is an error naming the row; a ModelMania
  backend without `years` is an error naming `<backend>.years`; success ratio stays null
  when the competitor passes nothing.

## Result
- `evals/src/advantage.rs`: one `PairSet` per competitor; the same tally code builds every
  pair. build123d fills the top-level `skipped`/`units`/`groups` (unchanged). Other backends
  go into `others.<backend>`, a Markdown section `# cadai vs <backend>`, and one README bullet
  (`- <backend>: cadai p/s, <backend> p/s over N pairs; cadai / <backend> ratios: ...`).
- Any backend name is accepted. A row without one is an error naming the row. A ModelMania
  top-level key without `years` is an error naming `<backend>.years`.
- An extra backend joins only the runs that have rows of it, so older runs list no skips.
- Checks: `evals/tests/advantage_backends.rs` (6, hand sums). The real results give the same
  `advantage.md` and README block; `advantage.json` gains `"others": {}`.
- Limit: no text-to-cad data in `bench/results/` yet. ModelMania for text-to-cad is T164.
