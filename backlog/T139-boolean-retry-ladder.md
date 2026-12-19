---
id: T139
title: Boolean retry ladder - fuzzy value, glue, seam rotation
status: done
priority: 2
depends: [T137]
---

## Goal
Booleans fail or give bad results on near-coincident faces and tangent contacts; users fix it
by hand with a fuzzy value or glue mode (`docs/research-complaints.md`, opportunity 3:
CadQuery #1183, #949, #2020; build123d #1390; OCCT forum threads on fuzzy/glue). cadai can do
this automatically: when a boolean fails or fails the T137 invariants, retry with a ladder.

## Acceptance criteria
- Ladder: plain → fuzzy 1e-7 … 1e-4 (relative to the model size) → glue mode when faces
  coincide → seam rotation of closed faces (T072 has one case). Stop at the first result that is
  valid and passes the T137 invariants. The observation says which step was used.
- Checks: reproducers from the cited issues rebuilt in cadai, expected volumes from formulas;
  each fails (or is wrong) without the ladder and passes with it. Existing boolean checks stay
  green; time of the golden evals does not grow measurably (the ladder runs only on failure).

## Research
Cited reproducers in cadai's OCCT 7.9.3 (`cad eval`): CQ #1183 (sphere − thin box) splits the
sphere (correct error, the box is 0.5 wide); CQ #2020 (crescent of two spheres) gives the right
volume 414.69 (the CQ bug is its `clean`); CQ #949 (two tori) touch along a circle, a correct
"edge contact" error; b123d #1390 needs a loft of many sections (file attachment), not rebuilt.
OCCT 7.9.3 also handles coaxial cylinders 1e-6 apart in radius, near-equal spheres, a tool
1e-6 wider than the part. What does fail in cadai: operands meant to touch with a gap of
1e-6..1e-5 (a face offset, or a turn of 1e-5°): plain union gives 2 solids (T021 error). In the
oracle (build123d `fuse(tol=)`), the 1e-6 gap joins from fuzzy 1e-6, the 1e-5 gap from 1e-5;
volume 2000 (+2e-5, the closed gap). No real case of a plain failure that glue or the seam split
repairs was found: those steps are checked with injected faults (`Faulty`, as T137).

Chosen:
- Kernel: `boolean_retry(op, a, b, retry)` with `BooleanRetry::{Fuzzy(d), Glue, SplitSeams}`;
  same result checks as the plain call (valid, a solid). Glue is `BOPAlgo_GlueShift`;
  SplitSeams splits every closed face of both operands first (the T072 code, forced).
- Evaluator: every solid boolean that has T137 checks (`+`, `-`, `&`, `union`, `difference`,
  `intersection`, pad/revolution/sweep/loft add and cut, mirror keep, pattern, group, feature
  cuts) runs through one ladder: plain; on any failure of the plain step (kernel error, T137
  invariant, T021/T022 connectivity) the retries run in order: fuzzy 1e-7, 1e-6, 1e-5, 1e-4
  times the diagonal of the operands' common bbox, glue, seam split. The first retry whose
  result passes all the same checks wins; else the plain error is returned unchanged.
- Report: a warning (the T137 channel, shown in the session observation) names the step, the
  fuzzy distance, and the plain failure: the result is approximate, the agent should know.
- No retry when the plain error is a time-window stop (a spent window fails every retry
  at once anyway).
- Zero cost on success: the ladder starts only after a failure.

Rejected: retries inside the kernel's `boolean_op` (the kernel does not know the T137 and
connectivity checks, which live in the evaluator); a fuzzy value as a language argument (the
agent must not tune tolerances); rotating the tool's seam by an angle (changes the geometry of
a tool that is not a solid of revolution about that axis; the seam split has the same effect).

Edge cases: a real gap (5 mm) stays the plain error; warnings pushed by a failed step are
dropped; persistent `Faulty` faults apply to retries too, so the T137 checks stay errors.

## Result
- Kernel: `boolean_retry(op, a, b, BooleanRetry::{Fuzzy(d), Glue, SplitSeams})`, same
  result checks as the plain call; the shim builds the BOP with `SetFuzzyValue`/`SetGlue`
  and splits closed faces first for `SplitSeams`.
- Evaluator: `boolean_ladder` around every checked solid boolean (`+ - &`, `union`,
  `difference`, `intersection`, pad/revolve/sweep/loft add and cut, mirror keep, pocket,
  groove, pattern, group). Order: plain, fuzzy 1e-7/1e-6/1e-5/1e-4 × the diagonal of the
  operands' common bbox, glue, split seams. The winner is reported as a `warning:` line with
  the step and the fuzzy distance; if none passes, the plain error stays.
- Real cases repaired: unions across a 1e-6 / 1e-5 gap and a 1e-5° turn (2 solids before;
  now 1 solid, volume 2000). Glue and seam steps are covered by injected faults only.
- Checks: `boolean_ladder.rs`, 15 tests (12 red first, 3 regression guards). No golden model
  or grammar example triggers a retry; 25/25 evals, ~0.69 s per release run.
- Known limits: the fuzzy step scales with the model size, so a 1000 mm assembly with a
  real 0.1 mm gap gets joined (with a warning), and later pattern copies get larger values.
  No check covers "no retry after a time-window stop". Glue/seam have no real reproducer.
