---
id: T032
title: Prepare paired benchmark sessions
status: done
priority: 9
depends: [T029]
---

## Goal
Measure agent performance on the T009 corpus.

## Acceptance criteria
- Produce cadai then build123d jobs for each task in order.txt order with only unchanged prompt.md as agent input.
- Reject empty lists, duplicate or unsafe task names and missing or blank prompts with source diagnostics.

## Research
T009 specifies order.txt instead of filesystem order. Use the trusted corpus with simple ASCII identifiers and keep T029 scoring files out of agent input. Split live isolation, 30 runs and reporting into T035 so the paired inputs can be checked independently.

## Result
benchmark_jobs prepares 30 jobs for 15 prompts and diagnoses malformed lists and prompts. Live execution remains in T035.
