---
id: T081
title: Hints for cylinder walls and full rounds at a boss
status: in-progress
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
Filled in phase 2.

## Result
Filled when closing.
