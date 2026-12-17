---
id: T063
title: Loft between profiles
status: ready
priority: 6
depends: []
---

## Goal
Transitions between two cross-sections (a square base that becomes a round neck, a tapered
arm) need a loft. build123d `loft()`, CadQuery `loft()` and FreeCAD Loft are the known names.
cadai has no way to build such a solid today.

## Acceptance criteria
- `loft(profiles, ruled=false)`: a solid through two or more closed profiles on different
  planes, in list order. `ruled=true` joins them with straight (ruled) faces.
- `loft_add(part, profiles, ...)` joins the loft to a part, like `pad`. New faces get the
  statement name as tag.
- Analytic checks (provenance next to the values):
  - circle r 10 at z 0 to circle r 5 at z 20, ruled → frustum volume π·20·(100 + 50 + 25)/3.
  - square 20 at z 0 to square 10 at z 30, ruled, same orientation → frustum of a pyramid
    30·(400 + 200 + 100)/3.
  - three equal circles r 5 at z 0, 10, 20 → cylinder π·25·20 (smooth and ruled).
- Golden eval part from the oracle (build123d `loft`): a square-to-round transition.
- Negative checks with line/col and a hint: fewer than two profiles; two profiles on the same
  plane; a profile with a hole (unsupported, say so); a twisted result that fails BRepCheck
  gives an error, not a silent output.
- `cad spec` and the modeling skill mention it.

## Research

## Result
