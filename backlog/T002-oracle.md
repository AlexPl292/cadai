---
id: T002
title: Independent oracle (build123d)
status: in-progress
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
