---
id: T066
title: Combine selections with + - &
status: ready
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

## Result
