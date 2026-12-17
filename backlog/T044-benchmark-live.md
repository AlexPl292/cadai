---
id: T044
title: Prioritize single-solid benchmark failures in Plan
status: blocked
priority: 9
depends: [T041]
---

## Goal
Measure agent performance on the T009 corpus.

## Acceptance criteria
- Plan prioritizes unresolved failures from the latest T041 publication. List failed cadai single solids in order, excluding successful rows, baseline and mount. Diagnose malformed score flags.

## Research
T038 emits four boolean scores. Follow T042 with a separate reader because ModelMania uses year records. Inspect the mount separately because it has assembly criteria. Split process isolation and live scoring into T047 for independent verification.

## Result

## Superseded
Blocked 2026-12-17 by the owner session: goal split repeatedly without a live run (split treadmill). Replaced by T048 (outer-loop runner, constitution rule 9). The T044 Plan change already committed stays.
