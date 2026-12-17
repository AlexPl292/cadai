# ModelMania dataset

SOLIDWORKS Model Mania, every year from 2000 to 2026: the north-star benchmark (T013 builds the data, T014 runs it).

- `manifest.json`: per year, the source URLs, material, units, official answers with provenance, and a `status`.
- `<year>/task.md`: what the agent gets — the official Phase 1 and Phase 2 text and the local drawing paths. It contains no answers.
- `data/<year>/`: the drawings. Gitignored: they are DS SolidWorks material. Keep them local; never commit or redistribute them.
  Get them with `scripts/fetch-modelmania.sh [--dry-run] [--force] [year ...]`.

## Rules

- An answer comes only from an official source (SOLIDWORKS blog, drawing, or solution video) or the community answer package. Each answer names its source. Never take an answer from cadai.
- If two sources disagree, record both values and the disagreement; do not pick one.
- `answers` holds only mass and volume (what cadai can measure). A factor of safety or deflection goes to `other_answers`; cadai has no FEA.
- `benchmark_ready.phaseN` is true only if that phase has an official mass or volume.

## State (2026-12-17)

- 27 years: 4 complete, 23 partial, 0 missing.
- Phase 1 scorable: 2009, 2010, 2011, 2013, 2019, 2022, 2023, 2024, 2025, 2026. Phase 2 scorable: 2023, 2024, 2025, 2026.
- The 2021 solution shows a minimum factor of safety of 3.3 at 07:23. Sampling every ten seconds revealed no mass or volume, so scoring counts are unchanged.
- Gaps: 2000–2007 give no material and no answer. 2008–2020 ask for a factor of safety in Phase 2. 2021 and 2022 have only one phase. The migrated community post lacks its spreadsheet attachment.
