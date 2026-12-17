---
id: T055
title: Trigonometric and angle number functions
status: ready
priority: 4
depends: []
---

## Goal
Drawings give angles (ModelMania 2025 "60.0° TYP", 2026 Phase 2 "reduce to 3 holes" on a
pattern, draft and chamfer angles). An agent needs sin/cos to place points on a bolt circle or
compute a drafted width. The language has only `sqrt`, `abs`, `min`, `max`, so an agent must
compute such numbers by hand, which costs turns and gives errors.

## Acceptance criteria
- New number functions, angles in degrees (the language uses degrees everywhere):
  `sin`, `cos`, `tan`, `asin`, `acos`, `atan` (results in degrees), `atan2(y, x)` (degrees),
  `radians(deg)`, `degrees(rad)`, `round(x, [digits])`, `floor`, `ceil`, `pow(x, y)`.
- Each function has a unit check with an expected value from a closed-form identity
  (e.g. `sin(30) = 0.5`, `cos(60) = 0.5`, `atan2(1, 1) = 45`, `tan(45) = 1`), provenance written
  next to the value.
- An end-to-end check: `hole(..., at=[[r*cos(a), r*sin(a), z] ...])` with three holes at 120°
  on a bolt circle gives the analytic volume (plate volume minus 3 cylinders).
- Negative checks with line/col and a hint: `asin(2)` (domain), `tan(90)` (undefined),
  wrong argument count, a non-number argument.
- `cad spec` lists the functions and states "degrees".

## Research
Filled in phase 2. Look at how `sqrt`/`min` are dispatched in `crates/cad-lang/src/eval.rs`.
Decide whether `tan(90)` checks `cos` against a tolerance.

## Result
Filled when closing.
