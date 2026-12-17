---
id: T036
title: Integrate live ModelMania sessions and baseline
status: done
priority: 9
depends: [T033]
---

## Acceptance criteria
Join T030 Sessions (normalized JSON stdout with both phases, turns and tokens) to complete manifest years. Return JSON with reports, wall milliseconds, per-phase scores and T027 summary. Reject missing or extra years and malformed reports or usage with context.

## Research
T030 captures raw bytes and Duration, T033 scores parsed phases. Join by year to avoid positional mismatches and count every complete year, including failed phases. Keep CLI event parsing outside aggregation so both baseline and cadai share scoring. Split live execution and publication into T039 because they require separate isolation and adapter checks.

## Result
Three synthetic checks cover JSON aggregation, inconsistent runs and independent phase totals. T039 owns live runs and publication.
