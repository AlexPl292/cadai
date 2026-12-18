---
id: T076
title: Symmetric extrude states its distance; `both=` is not a silent alias
status: ready
priority: 5
depends: []
---

## Goal
`extrude`/`pad`/`pocket` with `symmetric=true` spread the distance half on each side
(total = distance, like SolidWorks/FreeCAD "mid plane"). The spec does not say so. The
parameter also accepts the alias `both`, which in build123d (`extrude(..., both=True)`)
means the distance on each side, so total = 2 × distance. An agent that knows build123d gets
half the width without a warning. In a dry run of ModelMania 2010 I wrote
`extrude(side, 30, symmetric=true)` for a 50 mm wide hub. The part came out ±15 wide. The
first error showed up two statements later, as "the pocket splits the part" at the bore, and it did not point to the extrude.

## Acceptance criteria
- `cad spec` states for `extrude`, `pad` and `pocket`: with `symmetric=true` the distance is
  the total, half on each side (e.g. `extrude(rect(10, 10), 30, symmetric=true)` spans
  z = -15..15).
- `extrude(rect(10, 10), 30, symmetric=true)` has bbox z -15..15 and volume 3000
  (analytic). The test exists or is added.
- `extrude(rect(10, 10), 30, both=true)` is an error at `both=`. The message says that cadai
  has no `both=` and that `symmetric=true` takes the total distance (write `symmetric=true`
  with 2 × the per-side distance). The same holds for `pad` and `pocket`. `midplane=true`
  stays an alias of `symmetric`.
- No other function changes behavior. All existing checks that use `symmetric=` stay green, unchanged.

## Research
Filled in phase 2.

## Result
Filled when closing.
