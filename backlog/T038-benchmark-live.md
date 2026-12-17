---
id: T038
title: Report a single-solid benchmark session
status: done
priority: 9
depends: [T035]
---

## Goal
Measure agent performance on the T009 corpus.

## Acceptance criteria
- For a trusted T032 single-solid job produce JSON with task, backend, T026 verdicts against its T029 reference and T035 usage. Exclude prompts and events.
- Identify task and backend on bad usage, reference or measurement.

## Research
Keep scoring in the host because agents must never see references. Test with synthetic events and measured inputs before integrating two isolated environments and the mount's separate criteria in T041.

## Result
session_report combines four verdicts with usage and job identity. Three synthetic checks cover both backends, two references and contextual failures. Live runs remain in T041.
