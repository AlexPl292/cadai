# ModelMania dataset

SOLIDWORKS Model Mania, every year from 2000 to 2026: the north-star benchmark (T013 builds the data, T014 runs it).

- `manifest.json`: per year, the source URLs, material, units, official answers with provenance, and a `status`.
- `<year>/task.md`: what the agent gets — the official Phase 1 and Phase 2 text and the local drawing paths. It contains no answers.
- `data/<year>/`: the drawings. Gitignored: they are DS SolidWorks material. Keep them local; never commit or redistribute them.
  Get them with `scripts/fetch-modelmania.sh [--dry-run] [--force] [year ...]`.

## Rules

- An answer comes only from an official source (SOLIDWORKS blog, drawing, or solution video) or a community source (`community-answers.md`). Each answer names its source. Never take an answer from cadai.
- Each answer has a `tier`: `official` (default) or `community`. A community answer is scored only if two independent sources agree within 0.5 %; their values go to `value` and `alt_values`, and a phase passes on any of them. One-source or disagreeing community values go to `candidate_answers` and are not scored.
- If two sources disagree, record both values and the disagreement; do not pick one.
- `answers` holds only mass and volume (what cadai can measure). A factor of safety or deflection goes to `other_answers`; cadai has no FEA.
- `benchmark_ready.phaseN` is true only if that phase has a scorable answer: a mass in g (the year has a density) or a volume in mm^3. The scorer uses the mass if there is one, else the volume.
- Bench results report the tier of each scored phase (`tier`) and count each tier apart (`summary_by_tier`).

## State (2026-12-19)

- 27 years: 4 complete, 23 partial, 0 missing. "complete" counts official answers only.
- Phase 1 scorable: 2001, 2002, 2003, 2004, 2007, 2008, 2009, 2010, 2011, 2013, 2014, 2015, 2016, 2018, 2019, 2020, 2021, 2022, 2023, 2024, 2025, 2026. Phase 2 scorable: 2004, 2008, 2017, 2018, 2019, 2023, 2024, 2025, 2026.
- Community tier (T120): Phase 1 of 2001–2004, 2007 (volume), 2008, 2014–2016, 2018, 2020, 2021 (mass); Phase 2 of 2004 (volume), 2008, 2017–2019 (mass).
- The 2021 solution shows a minimum factor of safety of 3.3 at 07:23; its scored mass is a community answer.
- Gaps: 2000, 2005, 2006, 2012 and most Phase 2 answers have only candidates. The migrated community post lacks its spreadsheet attachment.
