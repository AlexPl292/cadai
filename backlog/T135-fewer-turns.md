---
id: T135
title: Fewer turns - self-check in the language and drawing-ready observation
status: done
priority: 2
depends: [T130]
---

## Goal
An agent with build123d must write extra code to measure its part (volume, mass, bbox) and
compare it with the drawing. cadai can save these turns: every eval result already has a
compact observation, and the language can state expectations. Make an agent need fewer
tool calls from first model to verified part (see `docs/vision.md`, "Competitive advantage").

## Acceptance criteria
- `expect(...)` in the language: e.g. `expect(result, volume=..., mass=..., bbox=..., tol=...)`
  and simple dimension checks (distance between two selected features). A failed expectation
  is a non-fatal report line with the measured value and the difference, at the line/col of the
  `expect`; the model still evaluates.
- `material(result, density=7.85, unit="g/cm3")` or a `density=` option: the observation
  then shows mass in g. Common materials by name (steel, aluminium 6061, ABS, PLA) with
  densities from a cited table.
- The default observation of `cad run` / MCP eval holds: validity, solids, volume, mass (when a
  density is set), bbox size, and the expect results, within ~100 tokens (budget check).
- Skills (short form, T131 budget) tell the agent to write expectations from the drawing first.
- Checks: language tests for expect pass/fail/positions, mass from density (analytic),
  observation budget test.

## Research
Split (1st split of this goal): the dimension check "distance between two selected features"
needs a distance query in the kernel and a number form of `expect`; it moves to T149. This
task does `expect` on a part, `material`, mass in the observation, skills.

Chosen approach:
- Two bare statements, no `name =`: `expect(...)` and `material(...)` (also the method form
  `result.expect(...)`), like an assert in Python. Any other bare statement is still the
  "does not assign" error. `x = expect(...)` or an `expect` inside an expression is an error
  ("a statement on its own line"). Grammar: EBNF, GBNF and an example in `grammar/examples`.
- `expect(part, volume=, area=, mass=, bbox=[dx, dy, dz], tol=0.001)`: `tol` is relative
  (0.001 = 0.1 %, like `pytest.approx(rel=)`); every given quantity is one check. A failed
  check is a line in `Model::checks`, not an error; the model still evaluates. Position: the
  `expect` name (call) or the method name (`result.expect`), as the parser places calls.
- `material(part, "steel")` or `material(part, density=7.85, unit="g/cm3")` (`kg/m3` too);
  the part argument is optional. One density per model (a part is one solid): a second
  `material` is an error. `mass=` checks are computed after the last statement, so the order
  of `material` and `expect` does not matter; `mass=` with no `material` is an error.
- Material table: SOLIDWORKS material library densities, the values the ModelMania drawings
  cite (`bench/modelmania/*/task.md`): plain carbon steel 7800 kg/m³ (`steel`), AISI 1020
  7900, AISI 304 8000, aluminium 6061(-T6) 2700, ABS 1020. PLA: 1240 kg/m³ (NatureWorks
  Ingeo 4043D data sheet). Names match without case, spaces, `-`, `_` (`Aluminum 6061-T6`).
- Observation: mass on the volume line `mass 367.049 g (7.8 g/cm3)` (with `(was ...)` in a
  diff); `expect ok: volume, mass, bbox` for passed checks; one `expect FAILED line L, col C:
  ...` line per failed check with measured, expected, difference and percent.

Rejected:
- `check = expect(...)` assignment: one more token pattern per check, and a value nobody uses.
- Absolute `tol`: volume, mass and lengths need different units; a relative tolerance fits all.
- Material attached to a shape value: a part is one solid, one density per model is enough
  and keeps `Value` unchanged.
- A bbox size column in the observation: the `bbox x 0..80` ranges already give the size,
  and `expect(bbox=)` checks it; changing the line breaks 8 existing assertions for no gain.

Edge cases: expected value 0 (relative tol: compare with an absolute 1e-9 floor); NaN/neg tol;
unknown keyword (suggest the nearest); empty `expect(part)`; non-shape target; bbox not 3
numbers; unknown material lists the known names; name and `density=` together.

## Result
Built:
- Bare statements `expect(...)` / `material(...)` (and `part.expect(...)`); parser, EBNF, GBNF,
  `grammar/examples/checks.cad`. Used as a value: error "a statement on its own line".
- `expect(part, volume=, area=, mass=, bbox=[dx, dy, dz], tol=0.001)` (relative tol) →
  `Model::checks`; `mass=` resolved after the last statement with the model density.
- `material(part, name)` / `material(part, density=, unit="g/cm3"|"kg/m3")`; table of 6
  materials (SOLIDWORKS library values, PLA from the Ingeo data sheet) → `Model::density`.
- Observation: `mass 367.049 g (7.8 g/cm3)` on the volume line, `expect ok: ...`, one
  `expect FAILED line L, col C: ...` line per miss. Example with mass, 3 passes and 1 miss:
  ~75 tokens (chars/4), budget 100.
- `cad spec expect` / `cad spec material` (section "checks"); both skills tell the agent to
  write the checks from the drawing first (+279 and +271 chars, inside the T131 budget).

Checks: `crates/cad-lang/tests/expect.rs` (23), `crates/cad-cli/tests/expect_docs.rs` (3).

Known limits:
- Dimension checks between features: T149.
- `undo` / `restore` observations do not repeat the expect lines (nor warnings).
- `expect` and `material` can still be variable names (`expect = 3`); the bare call form
  stays the statement.
- In `expect ok:` a `mass` check is listed after the other quantities of its statement.
