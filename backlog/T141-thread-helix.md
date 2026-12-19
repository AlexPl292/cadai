---
id: T141
title: Helix and robust thread feature with ISO presets
status: ready
priority: 3
depends: []
---

## Goal
Threads are a known pain for agents: several attempts in CadQuery, 6 iterations in an OpenSCAD
tool, union failures that drop the core (`docs/research-complaints.md`, opportunity 5). A
one-line `thread("M6", length=...)` that always gives a valid solid is a direct advantage.

## Acceptance criteria
- `helix(pitch, height, radius, ...)` as a path; `thread(spec, length, external=true|false,
  at=..., modeled=true|false)` with ISO metric coarse/fine presets (M2–M24) and a cosmetic mode
  (`modeled=false`: plain cylinder at the minor/pitch diameter plus a tag) for speed.
- Modeled threads built so the core is never lost (T137 invariants hold).
- Checks: M6×1 external thread over 10 mm: volume against the ISO profile formula (basic
  profile, document the formula and its source); internal thread in a nut; thread on a shaft
  with a chamfered end; errors for unknown specs. Golden part with a bolt and nut (oracle:
  build123d where it can build it, else formula only).
- (from T155) A cadai golden model for `hose_adapter_m24`: move its oracle from
  `bench/tasks/hose_adapter_m24/` to `evals/parts/` and point the reference there. Its flank
  face types (B-spline in the oracle) must match, or document why they cannot.

## Research
(empty)

## Result
(empty)
