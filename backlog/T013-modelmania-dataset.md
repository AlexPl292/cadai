---
id: T013
title: ModelMania dataset - all years, drawings and official answers
status: in-progress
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

## Result
