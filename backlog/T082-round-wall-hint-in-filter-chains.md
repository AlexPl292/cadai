---
id: T082
title: Round-wall hint when "#Z" drops a boss wall earlier in a filter chain
status: ready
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
Filled in phase 2.

## Result
Filled when closing.
