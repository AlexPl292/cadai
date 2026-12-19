---
id: T148
title: Bench sessions keep a per-turn token trace, so token spend can be attributed
status: ready
priority: 2
depends: []
---

## Goal
T131 could not say where live cadai sessions spend input tokens: bench sessions are not
persisted, and `bench/results` holds only session totals. Keep a compact trace of each session,
so a later plan sees which reads, retries or outputs cost the tokens (and whether the T131 cut
reached the live sessions).

## Acceptance criteria
- `bench_run` stores, per session, a compact trace from the stream-json events: for each tool
  call its kind (command name for Bash, e.g. `cad eval`, `cad spec`, `cad skills show`), the
  size in chars of its input and its output, and the cumulative input tokens of the API call
  after it.
- The trace goes next to the published result (one file per run, e.g.
  `bench/results/trace-<date>.json`), without model sources of the prompt or answers beyond
  what results already publish.
- A bin or report section sums per backend: chars read from docs (`cad spec`, `cad skills`),
  from tool outputs, and the number of evals; tested on a fixture stream with known sums.
- Tested with the fake agent (rule 9: no live session in the iteration).

## Research
(empty)

## Result
(empty)
