---
id: T041
title: Publish paired benchmark reports
status: done
priority: 9
depends: [T038]
---

## Goal
Measure agent performance on the T009 corpus.

## Acceptance criteria
- Write trusted host reports as a JSON array in T032 order to a new date.json in the supplied results directory.
- Reject missing, extra or mismatched task/backend rows before writing. Preserve existing files and reject path separators in dates.

## Research
T038 emits JSON with task and backend. Validate identity against benchmark_jobs while leaving mount-specific fields intact. Follow T039 create_new semantics with a separate filename. Split live isolation and mount scoring into T044 because they need separate environments and geometry checks.

## Result
publish_reports checks all 30 identities in sequence and writes trusted JSON rows without overwriting an existing result. Synthetic reports only. T044 owns live runs and mount scoring.
