---
id: T069
title: Fillet diagnosis tries failing edges with their neighbours
status: done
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
- Base: `eval.rs` edge-feature branch. On a failed batch of N > 1 sharp edges, each edge is
  tried alone (`alone`), and every edge in `alone` is listed as a culprit.
- Approach: group the sharp edges into connected groups by shared end points
  (`Kernel::edge_ends`, points within 1e-6 · part size). For each group with an edge in
  `alone` (F): probe the whole group once; if it works, no edge of F in it is a culprit.
  Else probe each e in F with the group's edges that work alone: (C \ F) ∪ {e}; e is a
  culprit only if that fails too. Extra probes ≤ |F| + groups ≤ 2·|F|, so the bound of
  T065 (≤ 200 single probes) at most doubles.
- Messages: culprits keep the T065 sentence ("Tried alone, these fail …: [...]") and hint.
  Edges that fail alone but work in their group follow in a separate sentence with "work
  together with the edges they meet". No culprit left → the T065 "fail only together"
  message (all edges work alone or in their group).
- Rejected: probing tangent chains only (OCCT's own propagation): the rim arcs meet the
  rim lines at a sharp corner, not tangent, yet need them. Rejected: probing every pair:
  quadratic, and a pair still leaves an open chain end.
- The T065 clamp model is a ModelMania solution and is not in the repo, so the timing
  criterion is met by construction (bound above), not by a timed test.
- Edge cases: a closed circle edge has both ends at one point (group of its own unless
  another selected edge meets it); groups of one edge need no extra probe.

## Result
- `connected_groups` (shared end points, tol 1e-6 · scale). An edge that fails alone is
  probed with its whole group, then with the group's edges that work alone; if one works,
  it is named apart ("work together with the selected edges they meet; keep them in one
  selection"), not as failing. Hint text says "the failing edges".
- Reproducer: the 2 rib lines are culprits; the 2 rim arcs are named apart. On the
  ModelMania 2025 Phase 2 scratch model 5 of 11 blamed edges move to the "together" list
  (0.85 s).
- Extra probes ≤ 2·|F|; the second probe is skipped when it equals the group.
- If `edge_ends` fails, every edge is its own group (T065 behaviour).
- Known limit: two edges that each fail alone and need each other, in a group with a real
  culprit (rim arcs plus a failing edge that touches the rim), are still blamed: the
  whole-group probe fails and each arc is probed without the other.
- Checks: 1 language test (failed first). Spec and modeling skill updated.
