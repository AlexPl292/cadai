---
id: T120
title: ModelMania - score the years with community-confirmed answers
status: ready
priority: 2
depends: []
---

## Goal
Only 7 years (11 phases) of ModelMania have official answers, and cadai already passes all of
them. A research pass on 2026-12-18 (owner session, not an iteration) scanned ~480 YouTube
videos (official at 1 frame/s, community at 1 frame/2 s) and found answers for most missing
years. The report is `bench/modelmania/community-answers.md`: per-year values, material,
source video id + timestamp, status `CONFIRMED` (official, or two independent sources within
0.5 %) or `candidate` (one source).

Add the CONFIRMED values to the benchmark so that more years are scored. Keep them apart
from official answers: a community answer is an external value, but weaker.

## Acceptance criteria
- `bench/modelmania/manifest.json` holds each CONFIRMED value from the report as an answer
  with `"tier": "community"` and its sources (video id, timestamp, channel), next to the
  existing official answers (`"tier": "official"`, default for the old entries).
  Candidates go to a separate `candidate_answers` field and are not scored.
- `benchmark_ready` becomes true for a phase with a CONFIRMED mass (Phase 1/2 mass years) or
  a CONFIRMED volume (2000–2007: no material; the scorer compares volume instead of mass).
- The scorer (T014 code) supports a volume answer and reports the tier in each result row.
  Bench reports show official and community results as separate counts.
- Where two confirmed values differ (e.g. 2014 P1 547.38 / 547.67 g), the tolerance covers
  both or the answer stores both and passes on either; write the choice in Research.
- Checks: manifest schema test (every scored answer has a tier and a source), scorer tests
  for a volume answer and for the tier field.
- No value is taken from cadai or build123d output (rule 2).

## Research
(empty)

## Result
(empty)
