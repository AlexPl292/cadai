---
id: T002
title: Independent oracle (build123d)
status: done
priority: 2
depends: [T001]
---

## Goal
A reference implementation that produces expected values for checks, independent of cadai code.

## Acceptance criteria
- `oracle/` is a `uv` project pinned to a build123d version.
- `oracle/measure.py <script.py>` runs a build123d script and prints JSON: `volume`, `area`, `bbox`, `face_count`, `edge_count`, `vertex_count`, `is_valid`, and face counts by surface type.
- It can also write a STEP file of the reference part (for later geometric comparison).
- A self-test: a 2×3×4 box gives volume 24 and 6 faces.
- `scripts/gate.sh` does not require the oracle (oracle runs when authoring checks, not on every gate).

## Research
- Approach: `uv` project in `oracle/`, Python 3.12, `build123d==0.14.0` (pulls `cadquery-ocp-novtk 8.0.1.1`, i.e. OCCT 8.0.1; cadai links OCCT 7.9.3 from Homebrew, so the oracle runs a different kernel build and a different modelling layer).
- Script contract: a build123d script binds the part to the global `result`. `measure.py` runs it with `runpy.run_path`, measures, prints one JSON object. `--step <path>` also writes STEP.
- Metrics: volume/area from build123d (GProp), bbox from `bounding_box()` (OCCT `Bnd_Box` can add a gap; use `optimal=True`), counts from `faces()/edges()/vertices()` (unique sub-shapes), validity from `is_valid` (BRepCheck), face types from `geom_type` names.
- Rejected: CadQuery (build123d is its successor, same kernel, cleaner API); FreeCAD (heavy install, no pip wheel).
- Edge cases: script without `result`, `result` not a Shape, script raising, missing file → non-zero exit, one-line message on stderr naming the script, no traceback (except the user script's own error message).
- Self-test: `cd oracle && uv run pytest` (not part of `scripts/gate.sh`).

## Result
- Built: `oracle/` uv project (Python 3.12, `build123d==0.14.0`, OCCT 8.0.1 via `cadquery-ocp-novtk`), `oracle/measure.py`, README section.
- Output: JSON with `volume`, `area`, `bbox {min,max}`, `face_count`, `edge_count`, `vertex_count`, `is_valid`, `face_types`. `--step <path>` writes STEP.
- Self-test: 10 pytest checks, all analytic (box 2×3×4: V=24, A=52, 6/12/8; cylinder r=1 h=2: V=2π, A=6π, 3 faces; STEP read-back; 6 error cases). Run: `cd oracle && uv run pytest` (~10 s).
- Rejects: missing script, no `result`, non-Shape `result`, empty part (no solid), script exception, `sys.exit()`, failed STEP write.
- Known limits: the oracle and cadai share the OCCT kernel family (different versions, 8.0.1 vs 7.9.3). A kernel-level bug common to both would not be caught; analytic values remain the stronger provenance where they exist.
