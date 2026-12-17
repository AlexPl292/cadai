---
id: T062
title: Sweep a profile along a path
status: ready
priority: 5
depends: []
---

## Goal
Bent bars, pipes, handles and rails follow a path. The bench task `pipe_elbow` (a Ø6 bar along
a line and a tangent quarter circle) needs today a revolve plus an extrude that the agent must
align by hand. build123d `sweep()`, CadQuery `sweep()` and FreeCAD Sweep are the known names.

## Acceptance criteria
- `sweep(profile, path)` (alias names include `pipe`): sweeps a closed profile along an open
  path. The path is a `polyline`-like 3D path of points and `arc(through, to)` items with
  tangent joins (`path3d(points)` or the same `polyline` items with 3D points; the research
  phase decides and writes the reason). The profile keeps its angle to the path (Frenet or
  corrected frenet; research decides).
- `sweep_add(part, profile, path)` and `sweep_cut(part, profile, path)` join and cut, like
  `pad` / `pocket`. The new faces get the statement name as tag.
- Analytic checks (provenance next to the values):
  - circle r 3 along a straight path of length 15 → volume π·9·15.
  - circle r 3 along a quarter arc of radius 10 → volume π·9·(π/2)·10 (Pappus).
  - the `pipe_elbow` path (line 15 + quarter arc R10) → sum of both, bbox from the path.
  - an annulus profile (r 3, hole r 2) along a line → π·(9 − 4)·L.
- Golden eval part from the oracle (build123d `sweep`).
- Negative checks with line/col and a hint: a profile radius larger than the path bend radius
  (self-intersection → invalid solid error, not a silent output); a path with a sharp corner
  (non-tangent join) gives an error that says to round the corner; an open profile.
- `cad spec` and the modeling skill mention it.

## Research

## Result
