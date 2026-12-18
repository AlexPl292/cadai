---
id: T071
title: A cutting tool of several separate solids
status: done
priority: 3
depends: []
---

## Goal
ModelMania 2026 Phase 2 (dry run) keeps three of four holes: `holes = cyl1 + cyl2 + cyl3`
fails with "`+` (union) gives 3 separate solids", and the hint tells to move the operands
together, which is wrong for holes. The holes are on faces at different heights, so one
`hole()` call cannot make them. Only a pattern may hold separate solids, so the agent had to
split the holes into a pattern plus a single cylinder and cut twice. build123d and CadQuery
let a tool be a compound of separate solids, so agents expect `a + b + c` or a list of tools
to work.

## Acceptance criteria
- `group(shapes)` (aliases `compound`, `tools`) takes a list of one or more shapes and
  returns their union as one value; the members may be separate (several solids), like a
  pattern. Overlapping members merge.
- Faces keep their `created_by` tags: after `part = plate - group([c1, c2])`,
  `part.edges(created_by=c2)` selects only the edges of the c2 hole.
- Checks (analytic):
  - box 60 × 40 × 10 minus `group` of three disjoint cylinders r = 3 through it: volume
    24000 − 3·π·9·10.
  - `group` of two disjoint boxes 1×1×1 and 2×2×2: volume 9, 2 solids.
  - `group` of two overlapping boxes 10×10×10 (second moved by 5 in X): volume 1500,
    1 solid.
  - Edges with `created_by=c2` after the cut: 2 circles of radius 3 (top and bottom rim).
- The one-solid rule stays: `part + group([a, b])` where `b` does not touch the part is an
  error, as for a pattern.
- Errors with position and hint: an empty list (at the call), an item that is not a shape
  (at the item), an argument that is not a list.
- The error for `a + b` of separate solids names `group([...])` and cutting one by one
  (`part - a - b`) in its hint.
- `cad spec` and the modeling skill mention it.

## Research
- Patterns already return one shape of several solids (`Evaluator::pattern`: plain kernel
  union of the copies, no one-solid check). `-` checks only that the part is not split, and
  `+` (`fuse_connected`) already rejects a multi-solid operand whose members do not all touch
  a single-solid part. Chosen: `group` = kernel union of the members, like `pattern`, so the
  existing rules cover its use.
- Tags: the kernel union keeps `created_by` tags (pattern copies keep theirs), so members
  keep their tags without extra work.
- Rejected: let `+` make multi-solid tools when both operands are tools: `+` cannot know
  whether the result will be a part or a tool, and the one-solid rule for parts stays.
- Rejected: `difference(part, [a, b, c])`: one more list form on an operator that agents
  call with two shapes; `group` also works with `&` and as a named tool.
- Edge cases: empty list; a member that is not a shape (error at the item); a list of one
  shape (returns it); overlapping members merge into one solid.

## Result
- `group(shapes)` [compound, tools]: kernel union of a list of shapes, members may be
  disjoint. Errors: empty list (at the call), non-shape member (at the item), non-list
  argument (type error with a `group([...])` example).
- The disjoint `+` hint names `group([a, b, c])` and `part - a - b`; the pattern-touch error
  now says "pattern or group".
- Checks: 10 language + 1 CLI, all analytic, all failed first on the `todo!()` stub.
- ModelMania 2026 Phase 2 rewritten with `group`: 31821.8 mm³ = 248.21 g (official 248.21 g).
- Known limits (review, minor): an error from an alias call names `group` (house style of every
  builtin); the method form `a.group([b])` gives a plain "at most 1 argument" error.
