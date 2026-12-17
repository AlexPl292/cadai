---
id: T055
title: Trigonometric and angle number functions
status: done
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
- Approach: new `Builtin` rows with `Kind::Num` params in `crates/cad-lang/src/eval.rs`, same
  dispatch as `sqrt`. Arity and type errors come from the shared argument binder; domain errors
  point at the call (the function name), like `sqrt` of a negative number.
- Degrees in, degrees out (`grammar/cad.ebnf` uses degrees for every angle: revolve, rotate,
  draft, csk_angle). `radians`/`degrees` convert for formulas taken from other sources.
- `sin`/`cos`/`tan` reduce the angle to [0, 360) first and return exact values at multiples
  of 90°, so `sin(180)` is 0, not 1.2e-16 (a hole at `r*sin(180)` lands exactly on the axis).
- `tan(90 + k·180)`: an error when the reduced angle is a multiple of 90 with odd quotient.
  Exact check after reduction; rejected: `|cos| < tol`, which also rejects valid steep angles.
- `asin`/`acos`: |x| > 1 + 1e-12 is a domain error; values within 1e-12 of ±1 clamp (round-off
  of `sqrt(2)/2*sqrt(2)` must not fail).
- `atan2(0, 0)`: an error (no direction); Rust returns 0, which hides a mistake.
- `round(x, digits=0)`: digits must be a whole number in 0..=15 (f64 precision).
- `pow(x, y)`: a non-finite result (e.g. `pow(-8, 1/3)`, `pow(0, -1)`) is an error.
- Rejected: a generic `math.` namespace (the language has no modules); radians as default
  (the rest of the language uses degrees, an agent would mix units).
- Grammar: function calls are generic in the parser and GBNF; no syntax change.

## Result
- Built: 13 number functions in `crates/cad-lang/src/eval.rs` (aliases `ceiling`, `power`),
  spec section `Numbers:` in `grammar/cad.ebnf` states "in degrees" and the bolt-circle form.
- `round` was already a fillet alias. The first argument decides: shape or selection → fillet,
  anything else (or `x=`) → number round. Check `round_of_edges_is_still_a_fillet`.
- Checks: `crates/cad-lang/tests/trig.rs` (18) + `spec_lists_the_number_functions_in_degrees`.
  Bolt circle: 3 through holes d 8 at r 30, 120° apart in 100×100×10 → 100000 − 480π.
- Passed on the stub: `wrong_argument_count` (arity comes from the builtin table, part of the
  stub) and the fillet-alias guard (precondition).
- Review: 3 findings, all fixed with red checks first: `rem_euclid` maps a tiny negative angle
  to exactly 360 (sin = −1); `round(1e300, 15)` overflowed to inf; `round(true)` gave a fillet
  error.
- Limits: `tan` is an error only at exact odd multiples of 90 after reduction; `tan(90 + 1e-13)`
  returns a huge number.
