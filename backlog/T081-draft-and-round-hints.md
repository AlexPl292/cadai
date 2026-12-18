---
id: T081
title: Hints for cylinder walls and full rounds at a boss
status: done
priority: 5
depends: []
---

## Goal
Two errors in the ModelMania 2024 dry run did not say the way out.
(1) `boss.faces("#Z").draft(...)` on a cylinder boss: "#Z" matches planar faces only, so
the selection is empty. The hint lists selector strings but not that a round wall needs
`type="cylinder"`. The skill teaches `part.faces("#Z").draft(5, XY)` for side walls.
(2) `full_round` of a rib top that ends at a round boss: "the round ends only at planar
faces". The working order (round the rib before the boss is added) is not named.

## Acceptance criteria
- `cylinder(15, 25).faces("#Z")` fails with a hint that names `type="cylinder"` (or
  `"%CYLINDER"`) for round walls, when the faces removed by `"#Z"` include a cylinder or
  cone whose axis is along the filter axis.
- The `full_round` error for a non-planar end neighbour names the order: round the rib
  before the boss is added (or the rib ends at a plane).
- The skill (`skills/cadai-modeling/SKILL.md`) draft line names how to select round walls.
- Both hints only for these cases: other no-match errors and other `full_round` errors keep
  their text (existing checks stay green).

## Research
- Selector: `"#Z"` (`Filter::Perpendicular`) uses the planar normal or line direction, so a
  cylinder wall has neither and is removed. `SubShape.axis` exists for cylinders and cones,
  so the no-match error can test the removed faces for a round wall along the filter axis.
- Ways out checked in `/tmp` before the checks: `cylinder(15, 25).faces(type="cylinder")
  .draft(5, XY)` is valid (a cone); plate + rib, `full_round`, then `+ boss` is valid.
- Rejected: make `"#Z"` also match round walls along Z. It would change every existing
  selection on parts with bosses and bores.

## Result
- `select.rs`: when a `"#"` step empties a face selection and removed a cylinder or cone with
  its axis along the filter axis, the hint names `type="cylinder"`, `"%CYLINDER"`,
  `type="cone"` and a draft example.
- `full_round`: the non-planar-neighbour error says to round the rib before the boss is
  added, or to build a slot-ended rib with flat ends.
- Skill draft line: select round walls with `type="cylinder"`.
- Checks: 5 in `crates/cad-lang/tests/round_wall_hints.rs`; 3 failed first, 2 negative pass by
  design.
- Known limit: the hint fires only when the `"#"` step itself empties the selection. A chain
  `faces("#Z", created_by=boss)` does not get it → T082. `part.faces("#Z").draft(...)` on a
  plate + boss still succeeds and leaves the boss wall undrafted without a message.
