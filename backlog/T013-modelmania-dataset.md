---
id: T013
title: ModelMania dataset - all years, drawings and official answers
status: done
priority: 6
depends: []
---

## Goal
SOLIDWORKS Model Mania (yearly since 2000) is the north-star benchmark: a dimensioned drawing (Phase 1), a design change (Phase 2), and an official mass answer for each. Phase 2 also tests parametric editing of the model history. Collect every year into a local, machine-usable dataset.

## Acceptance criteria
- `bench/modelmania/manifest.json`: one entry per year 2000–latest with: source URLs (drawings, solution video), material and density, units, official Phase 1 and Phase 2 answers (mass and/or volume), answer provenance (official blog/video vs community spreadsheet), and a `status` (complete | partial | missing) with the reason.
- `scripts/fetch-modelmania.sh` downloads the drawings into `bench/modelmania/data/<year>/` (gitignored: the drawings are DS SolidWorks material; keep them local, never commit or redistribute them).
- For each year, `bench/modelmania/<year>/task.md`: the Phase 1 and Phase 2 instructions as text (what to change in Phase 2), pointing at the local drawing files. No hints beyond the official text.
- Answers come only from official sources or the community answer package, cross-checked where both exist; disagreements are recorded, not resolved by guessing. Never derive an answer from cadai.
- Summary in Result: number of complete / partial / missing years.

## Research
Starting points:
- Official yearly listings: https://blogs.solidworks.com/tech/2022/02/23-years-of-model-mania.html (and the 2018/2020/2023 versions of the same post), https://www.solidworks.com/modelmania
- Community package with models, mass spreadsheet, winning times: https://3dswym.3dexperience.3ds.com/post/solidworks-user-forum/complete-model-mania-drawing-solution-package-with-models-and-winning-times_V85gAxL2RGui72pv5UpsWg (may need login; if so, record it and use the official sources).
- Known gaps: some years have only Phase 1 or only a video; 2018/2019 solutions reported hard to find.

Findings (2026-12-17, 4 parallel research agents, one per year range):
- Drawings: all 27 years (2000–2026) are downloadable (50 files). Most live on `blog-assets.solidworks.com`, listed on "26 Years of Model Mania"; 2000, 2016, 2018–2020 only via the archived 2022 listing; 2026 on Google Drive (linked from the official 2026 blog post).
- Answers: no official text source states any answer. The official solution videos show Mass Properties / Simulation dialogs; values were read from video frames. Phase 1 mass/volume found for 2009, 2010, 2011, 2013, 2019. Each mass/volume ratio equals the material density (2.7, 7.9, 7.9, 7.8, 7.8 g/cm^3): an internal consistency check of the readings.
- Phase 2 from 2008 to 2022 asks a SimulationXpress factor of safety, not a mass. 2000–2007 drawings give no material. 2021/2022 are single-phase virtual events.
- Community package (2000–2018 spreadsheet): attachments need a 3DEXPERIENCE login; no cross-check possible. 2021–2026 video transcripts: the tool to fetch them was denied in this session; those answers stay open.
- Schema decisions: `answers` holds only mass/volume (cadai-measurable); FoS/deflection go to `other_answers`; `benchmark_ready` per phase tells T014 what it can score; `status` complete/partial/missing as defined in the manifest.
- Rejected: deriving Phase 2 masses from the official SLDPRT files (needs SOLIDWORKS, and it would be our measurement, not an official answer); values from unrelated parts (2021 Student Challenge, a 2022 GrabCAD fan).

## Result
- Built: `bench/modelmania/manifest.json` (27 years, 2000–2026), `bench/modelmania/<year>/task.md` (official text only, local drawing paths, no answers), `scripts/fetch-modelmania.sh` (`--dry-run`, `--force`, year filter; rejects HTML pages served instead of a drawing), `bench/modelmania/README.md`.
- Summary: **0 complete, 27 partial, 0 missing.** Drawings for all 27 years (50 files, ~43 MB, gitignored).
- Scorable for T014: Phase 1 of 2009 (228.56 g), 2010, 2011, 2013, 2019 (official video values; mass/volume ratio matches the density). Phase 2: none (2008–2022 ask a factor of safety; others unpublished).
- Checks: 14 in `evals/tests/modelmania.rs`.
- Known limits: answers read from video frames (not text); no cross-check against the login-gated community spreadsheet; 2021–2026 answers not read (T016).
