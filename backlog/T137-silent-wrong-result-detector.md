---
id: T137
title: Detect silent wrong results of booleans, offsets and features
status: done
priority: 1
depends: []
---

## Goal
The most common agent failure in public reports is geometry that is "valid" but wrong: a union
drops a part, a cut removes nothing, an offset returns its input, a result is empty (see
`docs/research-complaints.md`, opportunity 2: ModelRift thread-core loss with `valid=True`;
torno report: 9 of 16 agent failures silent). `BRepCheck_Analyzer` does not catch these.
cadai must turn them into clear errors (or warnings) so an agent never builds on a wrong part.

## Acceptance criteria
- After every boolean and feature, cheap invariants (volume from `BRepGProp`):
  - union: volume ≥ max(input volumes) − tol, and ≤ sum; no input fully lost unless contained;
  - cut: volume < input volume when the tool intersects the input bbox and overlaps it;
    volume unchanged → warning "the cut removed nothing" naming the tool and its location;
  - intersect: volume ≤ min(inputs);
  - offset/shell/fillet/chamfer/draft: result differs from the input (volume or face count);
  - empty or zero-volume result → error.
- Violations are errors with line/col and a hint, except "no effect", which is a warning in
  the observation (some no-op edits are legitimate). Decide and document per op in Research.
- Checks: reproducers from the cited issues where they can be rebuilt (expected volumes from
  formulas), plus synthetic cases (cut outside the part, union of a contained solid). Every
  existing golden eval stays green (no false alarms).

## Research
State before: disjoint union and split cut are errors (T021/T022); a feature cut (`pocket`,
`hole`, `groove`, `sweep_cut`, `loft_cut`) that removes nothing is an error with "does not
overlap" (wrong when the tool does overlap and OCCT removed nothing); an empty boolean
(no solid) is a kernel error. `a - b`, `difference()`, `&`, unions and all finishing
features had no volume check. There is no warning channel.

Reproducers: the cited cases (ModelRift thread core, b123d #1332 helical cut, #1597 cone
seam, #1624 offset) need a helix (T141) or do not fail in cadai's OCCT build, so they cannot
be rebuilt. Silent kernel faults are injected instead: `cad_kernel::fault::Faulty` wraps a
kernel and makes one op return a wrong shape with success (union keeps `a`, cut keeps `a`,
cut adds the tool, intersection keeps `a`, fillet/chamfer/shell/draft/offset2d keep their
input, extrude returns its face). T139 (retry ladder) can reuse it.

Chosen per op (V = volume by `BRepGProp`, cached on the shape; tol = 1e-3 relative, above
the ~1e-4 integration noise on splines):
- union (`+`, `union`, `pad`, `revolution`, `sweep_add`, `loft_add`, `mirror keep=true`):
  error if V(r) > V(a) + V(b) + tol. If V(r) − max(V(a), V(b)) ≤ tol · min (the smaller
  operand seems lost or the result shrank), compute V(a ∩ b) once (only in this rare case):
  V(r) must equal V(a) + V(b) − V(a ∩ b), else error "material lost". If it does and the
  smaller operand lies inside the other: warning "adds nothing" (legit no-op edit).
  Pattern and group unions: same error checks, no warning.
- cut (`-`, `difference`): error if V(r) > V(a) + tol or V(a) − V(r) > V(b) + tol. If
  nothing was removed: error when V(a ∩ b) > 0 (the kernel ignored an overlapping tool),
  else warning "the cut removed nothing" naming the tool and its bbox.
- feature cut (`cut_some`): the same range and overlap checks; "removes nothing" stays an
  error (a feature that cuts nothing is always a mistake), but says "overlaps" when it does.
- intersection (`&`, `intersection`): error if V(r) > min(V(a), V(b)) + tol.
- fillet, chamfer, shell, draft: error if face count, volume and area equal the input's
  (the request always changes the part: sharp edges only, size > 0, angle ≠ 0; a draft
  about the middle of a face keeps the volume, so the area must count too). offset2d/inset:
  error if the area is unchanged (distance ≠ 0 is enforced).
- every statement whose value is a shape: error if V ≤ 0 or not finite (empty, a face, an
  inverted solid).
- warnings: `Model::warnings` (line/col, message, hint), appended to the session
  observation as `warning: line L, col C: ... Hint: ...`.

Rejected: bbox containment of the result (curved faces give loose `Bnd_Box`es of different
looseness before and after a boolean: false alarms); computing V(a ∩ b) on every union
(doubles the boolean cost); a check inside the kernel (the evaluator knows names and
positions for the message).

## Result
- Volume checks after every union (`+`, `union`, `pad`, `revolution`, `sweep_add`,
  `loft_add`, `mirror keep=true`, pattern, group), cut (`-`, `difference`, feature cuts),
  intersection; "unchanged" checks (faces, volume, area) after fillet, chamfer, shell,
  draft; area check after `offset2d`/`inset`; an empty or zero-volume shape is an error
  at its statement.
- Warnings: `Model::warnings`; the session observation ends with
  `warning: line L, col C: ... Hint: ...` (a cut that removes nothing, with the tool's
  bbox; a union whose smaller operand lies inside the other).
- `cad_kernel::fault::Faulty`: a kernel wrapper that injects silent wrong results (for
  T139).
- Checks: `silent_results.rs`, 18 tests. Every golden eval stays green (no false alarm).
- Union tolerance: |V(r) − expected| ≤ 1e-3 · V(smaller) + 1e-6 · V(larger), so one lost
  pattern copy shows; the "adds nothing" warning needs the volume unchanged to 1e-6.
- Known limits: a partial loss (part of an operand dropped, V(r) − max above 1e-3 of the
  smaller operand) is not caught: that needs V(a ∩ b) on every union. When the kernel's
  own intersection fails in the check, a cut that removes nothing is reported as "does
  not overlap" although the overlap is unknown (review minor, no reproducer). Review
  coverage gap left open: no fault test for union-adds and cut-removes-more branches.
