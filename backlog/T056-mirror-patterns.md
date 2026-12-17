---
id: T056
title: Mirror and linear / circular patterns of a feature
status: done
priority: 4
depends: []
---

## Goal
ModelMania parts repeat features: 2026 has 4X holes and 4X R10 bosses mirrored about two planes
and a Phase 2 that changes the hole pattern to 3; 2025 has "4 PLCS" hooks. SOLIDWORKS users
model these with Mirror, Linear Pattern and Circular Pattern. cadai can only list hole points.
An agent must write each copy by hand, which costs tokens and turns and gives errors.

## Acceptance criteria
- `mirror(shape, plane)` (alias `mirrored`): the mirror image of a shape about a plane value.
  `mirror(shape, plane, keep=true)` returns shape + its mirror image as one part (one solid,
  same union rule as `+`).
- `pattern_linear(shape, direction, count, spacing)` and
  `pattern_circular(shape, count, angle=360, axis=Z, origin=[0, 0, 0])` (aliases
  `linear_pattern`, `circular_pattern`, `polar_pattern`): the union of `count` copies of a shape
  (a tool body). The agent uses the result with `+` or `-`: `plate - pattern_circular(bolt, 6)`.
  With `angle=360` the copies are spread over the full circle (no copy on top of the first);
  with a smaller angle the last copy lands on `angle`.
- Copies of a tool may be disjoint (a pattern of holes); the "one connected solid" rule applies
  only when the pattern is added to or cut from a part. The spec states this.
- Faces of the copies keep the tags of the original (`created_by` still selects them).
- Golden eval parts with volumes from an analytic formula or the oracle (build123d `mirror`,
  `PolarLocations`, `GridLocations`), provenance next to the values:
  a plate with 6 holes on a bolt circle; a plate with a 3 × 1 linear row of slots;
  a part made of a half and its mirror image.
- Negative checks with line/col and a hint, nothing kept: `count` < 1 or not an integer;
  zero direction vector; zero spacing; `angle` 0.
- `cad spec`, the GBNF grammar (if it lists built-in names) and the modeling skill mention them.

## Research
- Kernel: new `Kernel::mirror(shape, origin, normal)` = `gp_Trsf::SetMirror(gp_Ax2(origin, normal))`
  through the existing `transformed()` helper (`BRepBuilderAPI_Transform`, copy = true). That
  helper already passes tags via `propagate()` (same as `move`/`rotate`). A mirror has a negative
  determinant; `BRepBuilderAPI_Transform` reverses the shells, so the volume stays positive. The
  checks assert a positive volume, validity and a correct cut on a mirrored solid.
- Patterns are built in the evaluator from `translate`/`rotate` copies and a chain of
  `Kernel::union` (OCCT fuse + `SimplifyResult`). Disjoint copies stay one compound of several
  solids. No new kernel call.
- Copy placement (build123d `PolarLocations`): `angle = ±360` → step `angle / count` (no copy on
  top of the first); otherwise step `angle / (count − 1)`, so the last copy lands on `angle`.
  Linear: copy i at `i · spacing · unit(direction)`; negative spacing goes the other way.
- Validation: `count` an integer in 1..=1000 (a cap so a typo cannot hang the session); direction
  not zero; spacing not 0; `0 < |angle| <= 360`. Errors at the argument, like `draft` angle.
- Union rule with a multi-solid tool. Old rule: error if the result has more solids than either
  operand. With a pattern of 3 bosses where only 2 touch the plate, the result has 2 solids
  ≤ 3 → wrongly accepted. New rule: also an error if one operand is a single solid and the
  result is not. Before patterns, every shape was one solid (cuts may not split), so this only
  changes unions with a pattern. Cuts already compare with the part (`not_split`).
- `mirror(shape, plane, keep=true)` = `shape + mirror` with the same union rule (`fuse_connected`).
- No new tag for mirror/pattern copies (same as `move`/`rotate`); `created_by` of the original
  statement selects the copies.
- GBNF lists no built-in names → no grammar change. `cad spec` = `grammar/cad.ebnf`.
- Rejected: a dedicated multi-solid "tool" value type (more surface, the agent sees a shape
  anyway); `BRepAlgoAPI_BuilderAlgo` for one-shot fuse (chain of fuses is enough for ≤ 1000).

## Result
- Built: `Kernel::mirror`; `mirror(shape, plane, keep=false)` [mirrored];
  `pattern_linear(shape, direction, count, spacing)` [linear_pattern];
  `pattern_circular(shape, count, angle=360, axis=Z, origin=[0, 0, 0])`
  [circular_pattern, polar_pattern]. Copies keep tags. Union rule: a single solid joined with
  a multi-solid pattern must stay one solid (own error that names the copies).
- Checks: 23 language checks (`crates/cad-lang/tests/patterns.rs`), 1 CLI spec/skill check,
  3 golden parts (`bolt_circle_plate` V = 100000 − 960π, `slot_row_plate` V = 13536 − 72π,
  `mirrored_bracket` V = 10000 − 90π; build123d values equal the analytic ones).
- Gate green, 17/17 evals.
- Limits: `count` ≤ 1000; patterns fuse copies one by one (O(count) fuses); a single solid
  cannot be added to a pattern tool unless the result is one solid (pattern the finished
  feature instead).
