---
id: T042
title: Run isolated ModelMania agents and baseline
status: done
priority: 9
depends: [T039]
---

## Acceptance criteria
Integrate T027 into Plan. Prioritize failed cadai years in the latest T039 publication. Provide a command listing each failed year once with failed phases, excluding baseline-only failures. Reject malformed phase flags with year context.

## Research
T039 stores two ordered booleans per year under cadai.years, so read those directly. Summary counts lose year identity. Split isolation, adapters and live measurement into T045 because each requires process-level verification independent of planning.

## Result
Plan now uses mania_failures on the newest paired publication. Two synthetic checks cover phase selection, baseline exclusion and malformed flags. Live execution remains in T045.
