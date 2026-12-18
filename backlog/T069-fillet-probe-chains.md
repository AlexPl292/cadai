---
id: T069
title: Fillet diagnosis tries failing edges with their neighbours
status: ready
priority: 3
depends: []
---

## Goal
When a `fillet`/`chamfer` batch fails, cadai tries each sharp edge alone and lists the edges
that fail alone as the culprits, with the hint "leave these edges out, fillet the rest first,
then these with a smaller radius". Some edges fail alone but work together with the edges
they meet: OCCT cannot end a fillet on the arc edge of a drafted pocket rim, but the closed
rim loop fillets fine. The diagnosis then blames good edges, and the hint makes an agent drop
fillets the drawing asks for (wrong mass) or shrink the radius for nothing. Found in a dry run
of ModelMania 2025 Phase 2 (drafted window pockets, "R2 all red fillets").

## Acceptance criteria
- An edge that fails alone is tried again together with the other selected sharp edges
  connected to it (sharing a vertex, transitively: its connected group within the selection).
  If the group works, the edge is not a culprit.
- The message lists as culprits only edges that fail both alone and in their group. Edges
  that need their neighbours are named separately ("work only together with the edges they
  meet"), or not at all; the hint "leave these edges out" never names them.
- Reproducer (language test, oracle: the `rim` statement evaluates, i.e. the rim group works):
  ```
  T = XY.offset(40)
  blk = box(100, 40, 40).move(-50, -20, 0)
  w = rect(60, 20, center=true, plane=T) - circle(30, at=[-50, 0], plane=T) - circle(30, at=[50, 0], plane=T)
  p = blk.pocket(w, 15)
  d = p.draft(p.faces(created_by=p) - p.faces("+Z", created_by=p), 5, T)
  rib = d + box(1, 6, 10).move(-0.5, 12, 40)
  rim = rib.fillet(rib.edges(created_by=p, min_z=39.9), 2)
  f = rib.fillet(rib.edges(created_by=p, min_z=39.9) + rib.edges(">Z", "|Y", created_by=rib), 2)
  ```
  The error of `f` names the two rib top lines (length 6, 1 mm apart) as failing and does not
  name the two radius-30 rim arcs in the "leave out" list. Today it names all four.
- Unchanged behaviour: the existing T065 checks (clamp edges that fail alone, the
  "fail only together" message, the 200-edge bound) stay green.
- The probe stays bounded: group probes count toward the same limit; the time on the T065
  clamp fixture stays within 2× of today.
- `cad spec` text for edge features states the rule in one sentence.

## Research

## Result
