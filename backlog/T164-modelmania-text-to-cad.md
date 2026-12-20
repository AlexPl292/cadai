---
id: T164
title: ModelMania sessions for the text-to-cad bench backend
status: ready
priority: 3
depends: [T160]
touches: [cad-evals, bench]
---

## Goal
`bench.sh --backends cadai,build123d,text-to-cad` runs text-to-cad (build123d plus its agent
skills) only in the tasks suite; ModelMania with that backend stops with an error. The
ModelMania publication (`bench/results/modelmania-<date>.json`) has fixed `cadai` and
`build123d` sides. ModelMania is the harder, drawing-based suite, so text-to-cad must run it.

## Acceptance criteria
- With text-to-cad in `--backends`, every selected ModelMania year runs one text-to-cad
  session; it saves `phase1.py` + `phase1.step` (and Phase 2 likewise); the host measures
  the STEP files with `oracle/measure.py` and scores them as for the other backends.
- The publication gets a `text-to-cad` side in the same shape as the other sides; its rows
  record the pinned text-to-cad release and plugin commit. Files without that side still load
  (`mania_failures`, `advantage`).
- Fake-agent checks (rule 9) for a three-backend ModelMania run.

## Research
(empty)

## Result
(empty)
