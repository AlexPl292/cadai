---
id: T142
title: Selection echo - show what a selector picked
status: in-progress
priority: 3
depends: []
---

## Goal
Wrong fillet/chamfer edges are a top LLM failure (`docs/research-complaints.md`, opportunity 6:
build123d #1011, FreeCAD #20071): the agent cannot see what its selector picked, and tangent
propagation silently adds edges. Echo every selection in the eval observation, compactly.

## Acceptance criteria
- For each feature that takes a selection (fillet, chamfer, shell, draft, pocket on face, ...),
  the observation lists: count of picked edges/faces, count added by tangent propagation, and a
  short location summary (e.g. "4 edges, z=10, around x∈[0,40] y∈[0,20]"), within a token budget
  per feature (set it in the test).
- Empty selection is an error (if not already), with the nearest candidates named.
- Checks: fillet on `edges("|Z")` of a box → "4 edges"; a tangent chain adds edges → the count of
  added edges is shown; budget test for the observation size.

## Research
- Observation path: `Session::eval` (cad-lang) builds the text from `observe()` plus `expect`
  and warning lines. `cad eval` and the MCP server both use `Session`. The echo goes there as
  extra lines from a new `Model::echoes` list, filled by the evaluator.
- Ops that take a selection (`Args::edges`/`Args::faces`): fillet, chamfer, shell, draft, hole
  (on a face), full_round, outline. `pocket` takes a profile, not a selection: nothing to echo.
- Picked count: the edges a fillet/chamfer really gets (`sharp_edges`: seams and smooth edges
  dropped); dropped ones shown as `N smooth skipped`.
- Tangent propagation: `chain_from` (already used by the error diagnosis) gives the selected
  edges plus every edge that continues one of them with a parallel tangent. Added = chain
  edges that are sharp and not selected. This is what OCCT's ChFi3d propagates along.
- Location: bbox of the picked items (+ added edges); an axis with zero extent prints as
  `z=10`, else `x 0..40`. Numbers via `observe::fixed` (6 significant digits of the scale).
- Format, one line per selection: ``select fillet `r`: 1 edge +7 tangent, x 0..40 y 0..20 z=10``.
- Budget: the golden-part observation test caps the whole observation at 150 tokens. A part
  with many fillets would pass it, so the session shows only the last 3 echo lines and
  `+N earlier selections`. Per line ≤ 30 tokens (session estimator).
- Empty selection: already an error in `cad_core::select::select` ("no edges match: … Before
  `<step>` there were N edges (<summary>)"), so the candidates are named. A regression check
  only.
- Rejected: echo in `cad_core::observe::Snapshot` (it holds the result part only, and the
  selections belong to statements, not to the result); echo inside the error text only (the
  agent needs it on success, when the wrong edges silently round).
- Edge cases: unnamed statement (`result.fillet(...)` as bare call has no name → statement
  name is the function); selection of a face in `hole`/`outline` → `1 face`.

## Result
(empty)
