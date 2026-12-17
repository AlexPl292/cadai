---
id: T033
title: Live ModelMania sessions and baseline
status: done
priority: 9
depends: [T030]
---

## Goal
Use the T030 runner for real sessions with read isolation.

## Acceptance criteria
Score both phases of one normalized session against a manifest year. Use validity and official gram masses with default or explicit fractional tolerance. Reject malformed measurements and missing gram references with year and phase.

## Research
All complete years use grams. Select by quantity and unit because 2025 also lists volume. Reuse T014 score_phase. Keep answers outside T030 scratch directories. CLI isolation and live runs require separate integration in T036.

## Result
score_session returns two pass flags for normalized reports. Two synthetic checks passed. Live comparisons remain in T036.
