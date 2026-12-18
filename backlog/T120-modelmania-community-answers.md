---
id: T120
title: ModelMania - score the years with community-confirmed answers
status: done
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
Approach:
- Answer entry: `tier` (`official` | `community`; missing = `official`, so old entries stay valid).
  A community entry keeps `provenance: "community"` and `source` (first video URL, as the
  existing schema test needs) and adds `sources: [{video, time, channel}]`.
- Two confirmed values that differ: one entry, `value` = the value with more sources or more
  digits, `alt_values` = the others. The scorer passes if the measurement is within the
  tolerance of any of them. Rejected: a wider tolerance (it would also widen the official
  scoring rule and hide which values the sources gave).
- Scorer answer choice per phase: a mass in g if the phase has one, else a volume in mm³.
  It compares the report's `mass_g` or `volume_mm3`. Official years keep the mass choice.
  (Rejected: "mass only if the year has a density": the old scorer fixtures have no material.)
- Session report: `volume_mm3` is recorded even if the year has no density (2000–2007);
  a missing density is an error only for a phase whose answer is a mass.
- Result rows get `tier: [phase1, phase2]` (`null` for an unscored phase); each side of the
  published file gets `summary_by_tier: {official, community}` in the `summary` format.
  `summary` (all tiers) stays, so older readers and tests keep working.
- `benchmark_ready.phaseN` = the phase has a scorable answer (mass with density, or volume).
  Two old checks (`official_2020_search`, `official_2021_results`) assert `benchmark_ready`
  false for 2020/2021 because no official mass existed; with community answers this rule is
  wrong. `test-fix:` commit: they now assert that no official mass/volume exists.
- Confirmed values (report table "CONFIRMED"):
  mass 2008 P1/P2, 2014 P1, 2015 P1, 2016 P1, 2017 P2, 2018 P1/P2, 2019 P2, 2020 P1, 2021 P1;
  volume 2001 P1, 2002 P1, 2003 P1, 2004 P1/P2, 2007 P1.
  Candidates (one source or disagreeing): 2000 P1/P2, 2001 P2, 2003 P2, 2005 P1/P2, 2006 P1/P2,
  2007 P2, 2011 P2, 2012 P1/P2, 2013 P2, 2015 P2, 2016 P2, 2017 P1, 2019 P2 dissent, 2020 P2,
  2021 dissent.
- 2015 has no density in the manifest. AISI 1020 is 7900 kg/m³ in the SOLIDWORKS library
  (2010/2011 official mass/volume ratio); the community 130.21 g / 16482.91 mm³ agrees (7.8998).
  Set it so 2015 P1 scores its mass.
- 2021: `units.mass` becomes `g`; task.md asks for the mass. The 981.35 g dissent (−0.33 %) is a
  candidate and a disagreement note; the default 0.5 % tolerance covers it anyway.
- Edge: the 2001 P1 pair differs by 0.17 % (> the 0.1 % agreement limit), so 2001 gets a
  disagreement note.

## Result
- Manifest: 17 community answers (11 mass, 6 volume) with `tier`, `sources`, `alt_values`;
  candidates of 15 years in `candidate_answers`. All values and video ids trace to
  `community-answers.md`.
- Scorable phases: Phase 1 10 → 22 years, Phase 2 4 → 9 years.
- Scorer: volume answers, `alt_values`, `tier` per row, `summary_by_tier`. Bench session
  records `volume_mm3` without a density on mm drawings; an inch year with a mm³ answer is an
  error, not a silent score (review check).
- Checks: `mania_community.rs` (4), `mania_tier.rs` (8), `bench_volume.rs`,
  `bench_volume_units.rs`; test-fix of the 2020/2021 readiness asserts.
- Known limit: the `bench.sh` stdout line still counts all tiers together (exact-format tests
  depend on it); the published `modelmania-<date>.json` is the report with tier counts.
- Not done: no live bench run on the new years yet (outer loop).
