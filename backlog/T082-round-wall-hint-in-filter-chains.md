---
id: T082
title: Round-wall hint when "#Z" drops a boss wall earlier in a filter chain
status: done
priority: 6
depends: []
---

## Goal
`"#Z"` keeps planar faces only. When it removes a cylinder or cone wall whose axis is along Z
and a later filter empties the selection, the no-match hint names only the last filter. Example:
`(box(40, 20, 5) + translate(cylinder(6, 20), 30, 10, 0)).faces("#Z", created_by=boss)` fails
with "Remove or relax `created_by=boss`" and does not say that the boss wall is a cylinder
(select it with `type="cylinder"`). The single-filter case (`cylinder(15, 25).faces("#Z")`)
already has this hint.

## Acceptance criteria
- The example above fails with a hint that names `type="cylinder"`.
- A chain where no "#" step removed a cylinder or cone along its axis keeps its hint (no
  `type="cylinder"`), e.g. `box(10, 10, 10).faces("#Z", min_z=50)`.
- Existing selector checks stay green.

## Research
- Current code (`select.rs`, T081): the hint checks only the `before` set of the failing step,
  and only when that step is the `"#"` filter.
- Approach: each `"#"` step on faces records the round walls (cylinder/cone, axis along the
  step direction) it removed. When a later step empties the selection, those walls are run
  through the steps after the `"#"` step (extreme steps skipped). If one survives, the hint
  names `type="cylinder"` and the `"#"` step. The single-filter case is the same rule with no
  later steps.
- Rejected: hint whenever any `"#"` step removed a round wall. It misleads when the later
  filter removes that wall too (e.g. `created_by=plate`, or a position filter past the boss).
- Edge cases: extreme steps run last and compare items with each other, so they are skipped in
  the survivor test; edges never get the hint (as in T081).

## Result
- Built (`select.rs`): each `"#"` step on faces records the round walls around its axis that it
  removed. When a later step empties the selection and one of those walls passes every step
  after the `"#"` step (extreme steps pass), the hint names `type="cylinder"` and the `"#"`
  step. The T081 single-filter case is the same rule with no later steps.
- Checks 0919b75: 2 language tests; the boss example failed first for the expected reason, the
  box negative passes by design.
- Manual: `part.faces("#Z", created_by=plate, min_z=50)` gives no round-wall hint (the later
  filters also drop the boss wall).
- Known limit: that negative case has no check (not in the criteria); reviewer noted it.
