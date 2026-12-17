---
id: T066
title: Combine selections with + - &
status: in-progress
priority: 4
depends: []
---

## Goal
Drawings give finishing rules as sets: "all red edges R2, except the hole edges", "fillet all
outer edges except the slot". Today an edge or face selection cannot be combined:
`part.edges() - part.edges(created_by=bore)` fails with "`-` cannot combine a selection and a
selection". The agent must find a filter that matches exactly the wanted edges, or fillet in
many separate steps. CadQuery and build123d both allow `+`/`-`/`&` on selections (ShapeList),
so agents already write this form.

## Acceptance criteria
- For two selections of the same part and the same kind (edges with edges, faces with faces):
  `a + b` union, `a - b` difference, `a & b` intersection, without duplicates. The result is a
  selection usable everywhere a selection is (`fillet`, `chamfer`, `shell`, `draft`, ...).
- Checks (analytic, box 20×20×10 has 12 edges and 6 faces):
  - `edges() - edges("|Z")` gives 8 edges; filleting them with 1 gives the oracle volume
    (build123d, the same 8 edges of the same box).
  - `edges(">Z") + edges("<Z")` = 8 edges; `edges("|Z") & edges(">X")` = 2 edges.
  - `faces(">Z") + faces("<Z")` in `shell(…, 2)` gives an open tube: volume 20·20·10 −
    16·16·10.
- Errors with line/col at the operator and a hint: selections of different parts; edges with
  faces; a difference that leaves nothing ("no edges left after `-`").
- `cad spec`, the GBNF-relevant spec text, and the modeling skill mention it.

## Research
- Approach: a new arm in `Ev::binary` for `(+|-|&, Selection, Selection)`. A selection value is
  `Value::Selection(Rc<Selection>, Rc<shape>)`; the shape `Rc` is shared by every reference to
  one variable, so "same part" = `Rc::ptr_eq` (the same test `fillet`/`shell` use against the
  receiver). Items are identified by their index into `Kernel::edges`/`faces` of that shape.
- Order: union keeps the left items, then the new right items; difference and intersection
  keep the left order. No duplicates (index sets).
- Empty result: `-` and `&` can leave nothing. A selector already errors on 0 matches, so an
  empty set is an error at the operator ("no edges left after `-`"; "no edges in both sides
  of `&`").
- build123d `ShapeList` has `+` (concatenation, may duplicate), `-` (difference), `&`
  (intersection); CadQuery `Workplane` `+`/`-`/`&` the same. cadai de-duplicates the union.
- Rejected: a set-op method (`edges().minus(...)`): agents already write the operator form.
  Rejected: comparing selections of different parts by geometry: an edge of a moved copy is a
  different edge; the error names both parts.
- Edge cases: edges with faces (error, names both kinds); selections of two parts (error,
  names both); `edge(...)` (one item) combines like any selection; the old type error for
  `selection - selection` would make a plain "is an error" check pass, so negative checks
  assert the message.
- Oracle: build123d `fillet(b.edges() - b.edges().filter_by(Axis.Z), 1)` on the 20×20×10
  box: volume 3966.4306688196 (GProp eps 1e-6/1e-9/1e-11 agree to 3e-11). Analytic cross-
  check: a mitred rim removes A·(centroid path), A = (1 − π/4)·r², centroid inset
  d = r(10 − 3π)/(12 − 3π); 4000 − 2·A·(80 − 8d) = 3966.43067.

## Result
- Built: `selection + selection` (union, no duplicates), `-`, `&` in `Ev::combine_selections`
  (`crates/cad-lang/src/eval.rs`). The result keeps the source part, so `fillet`, `chamfer`,
  `shell`, `draft` and the rest take it unchanged.
- Errors at the operator: mixed kinds, different parts (names both), empty `-` ("no edges left
  after `-`"), empty `&`.
- Checks: 12 language (11 failed first on the `todo!()` stub; the `selection * 2` guard
  passes by design) + 1 CLI spec/skill check. Fillet of the 8 horizontal edges:
  3966.4306688196 (build123d), shell tube 1440 (analytic).
- Known limit: selections from two different variables that hold equal shapes count as
  different parts (identity, not geometry).
