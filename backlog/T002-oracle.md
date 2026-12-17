---
id: T002
title: Independent oracle (build123d)
status: ready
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

## Result
