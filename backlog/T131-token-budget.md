---
id: T131
title: Token budget - cadai sessions cost no more than build123d
status: ready
priority: 1
depends: []
---

## Goal
cadai bench sessions use 7–28 % more input tokens than build123d sessions (2026-12-18/19 runs;
ModelMania 2.80 M vs 2.19 M). The model knows Python/build123d from training; for cadai it reads
skills (~18 KB) and the spec, and tool outputs may be verbose. Find where the tokens go and cut
them. Target: cadai input tokens per solved task ≤ build123d (measured by the next live runs).

## Acceptance criteria
- Measurement (offline, no live session — rule 9): a script/test reports the token size of
  everything a cadai session reads: `cad skills show` outputs, `cad spec` / MCP `spec`, the
  bench session prompt, and typical `cad run` outputs (success, error) for the eval parts.
  Token count by a fixed tokenizer proxy (e.g. `tiktoken` cl100k in `oracle/` env, or chars/4),
  written down in Research with the numbers per item.
- From the logs of the published live sessions (`bench/results/*`, session sources and the
  `.autopilot/logs/*-bench.log` transcripts if present), list where cadai sessions spent tokens
  that build123d sessions did not (reading docs, retries, large outputs).
- Cut: a short default skill (core workflow + language card), the rest on demand by topic;
  terse tool outputs by default (detail on request). Budget checks in the gate: the default
  skill + session prompt stay under a fixed token budget written in the test (set it ≥ 40 %
  below today's size).
- The skill integrity check (no benchmark answers in skills) stays green.

## Research
(empty)

## Result
(empty)
