---
id: T164
title: ModelMania sessions for the text-to-cad bench backend
status: done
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
State after T160/T165:
- `check_suite` rejects ModelMania with text-to-cad (the T164 error). `run_years` loops over
  a fixed `["cadai", "build123d"]` and `mania_inputs::publish` takes exactly two sides.
- `mania_session` measures `<phase>.cad` / `<phase>.py`; text-to-cad needs `model_files`
  (measure `<phase>.step` with `oracle/measure.py`, keep `<phase>.py` as `source`), as the
  task rows do.
- `bench-agent.sh` asks every ModelMania session for `phase1.<ext>`; text-to-cad must also be
  asked for the STEP exports. The fake agent already writes `phase<N>.py` + `.step` there.
- Readers: `advantage` reads every side of a ModelMania file (T165: `others.<backend>`);
  `mania_failures` reads only `cadai.years`. Both already load files without a text-to-cad
  side (existing tests use two-side files), so no reader change is needed.

Approach:
- One session per selected year and backend in `--backends` order. The publication gets one
  side per backend of the run (`{cadai, build123d, text-to-cad}`), each from the same
  `summarize`. `publish` becomes a list of `(backend, sessions)`.
- Pin: a text-to-cad year report gets `backend_version` (from `<t2c_home>/version`, as task
  rows); a missing pin is a report error, as for task rows.
- Prompt: text-to-cad ModelMania sessions save `phase1.py` and export `phase1.step` (Phase 2
  likewise).
- Summary line keeps counting cadai (unchanged).

Changed existing checks (the criteria remove the T164 error): `backends_list_is_checked`
(two ModelMania cases), `modelmania_with_text_to_cad_fails_even_when_the_date_ran` (becomes:
a run of a published date is skipped like for the other backends),
`the_install_runs_only_after_the_backends_are_checked` (its `--suite all` case needs another
invalid list).

Rejected: a separate `modelmania-text-to-cad-<date>.json` file (readers would need a second
lookup; one file keyed by backend already works for `advantage`).

Edge cases: a missing `phase1.step` with `phase1.py` present (phase error, source kept); a
`cadai,text-to-cad` run (no build123d side; `advantage` lists the build123d skips).

## Result
Built:
- `check_suite` no longer rejects ModelMania with text-to-cad; `bench.sh --suite modelmania|all
  --backends cadai,build123d,text-to-cad` runs.
- `run_years` runs one session per year and backend in `--backends` order;
  `mania_inputs::publish_sides` writes one side per backend (`publish` stays as the
  two-side wrapper).
- text-to-cad phases: `phase<N>.step` measured by `oracle/measure.py`, `phase<N>.py` as
  `source`; the year report has `backend_version` (missing pin = report error).
- `bench-agent.sh` asks text-to-cad ModelMania sessions for `phase<N>.py` + `.step`.
- Checks: 5 new fake-agent tests + 3 T160 tests adapted (see Research). Gate green, 31/31 evals.

Limits:
- No live session ran (rule 9); the first real three-backend ModelMania run is the proof that
  the agent exports the STEP files from the drawing prompt.
- No check runs a `cadai,text-to-cad` list in ModelMania (reviewer minor); the advantage
  reader lists the build123d skips there by code reading.
