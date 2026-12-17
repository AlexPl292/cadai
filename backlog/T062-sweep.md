---
id: T062
title: Sweep a profile along a path
status: done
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
- Path: a new builtin `path3d(points)` [path_3d, spine, sweep_path, polyline3d] returns an open
  3D path value: 3D points and `arc(through, to)` items with 3D points. Reason: `polyline`
  (alias `path`) closes into a planar face in plane coordinates; a sweep path is open and 3D,
  so one name for both would mix two value types. `arc` gives a 3D arc when both points have 3
  numbers. `sweep` also takes the item list directly (`sweep(c, [[0, 0, 0], [0, 0, 15]])`).
- Kernel: `Kernel::sweep(profile, start, &[PathSegment])` builds the wire (lines,
  `GC_MakeArcOfCircle`) and sweeps like build123d `Solid.sweep`: `BRepOffsetAPI_MakePipeShell`,
  `SetMode(false)` (corrected Frenet: the profile keeps its angle to the path, least twist),
  `Transformed` transitions, `Add(wire, false, false)`, `MakeSolid`; outer wire and each hole
  wire separately, holes cut from the outer solid. Result validated (`checked`).
- Probe (build123d, OCCT 8.0.1; `Gauss-Kronrod` volume): circle r 3 along line 15:
  424.115008 (= 135π); along quarter arc R 10: 444.132198 (= 45π²); line 15 + quarter arc:
  868.247206; annulus r 3/2 along line 15: 235.619449 (= 75π). Faces analytic (cylinder,
  torus, plane caps).
- build123d returns a *valid* solid for two silent-wrong cases, so cadai checks them before
  the kernel, in the language (it knows the item positions):
  - sharp corner (line then line at 90°): build123d volume 424.1 = only the first leg.
    cadai: unit tangents at each join must agree within 1e-6, else an error at the corner
    item with "round the corner with an `arc`".
  - profile r 12 along a bend R 10: BRepCheck valid, volume 13892 (self-overlapping).
    cadai: the profile reach (largest distance from the path start to its boundary) must be
    below every arc radius; else an error at the arc item. Reach from the profile edges:
    circle edges |c − p| + r, other edges their end points and bbox corners (conservative:
    can reject a profile that only just fits).
- Further checks: path needs a start point and at least one more item; repeated points;
  collinear arc points; 2D points in `path3d` / 3D arc in `polyline`; profile plane parallel
  to the path start (|n · t| < 1e-3 sweeps to no volume).
- Rejected: `BRepOffsetAPI_MakePipe` (sweeps a face in one go, but a different algorithm than
  the oracle's); pure Frenet (twists on non-planar paths); splines and helices in the path
  (not needed for `pipe_elbow`; follow-up if a bench case needs them); moving the profile to
  the path start automatically (build123d does not; an offset profile is a valid use).
- Edge cases: open profile (polyline not closed → existing error); a closed path (left to
  the validity check); a path given as a 2D list.

## Result
- Built: `path3d(points)` [path_3d, spine, sweep_path, polyline3d]; `arc` takes 3D points;
  `sweep(profile, path)` [pipe, swept], `sweep_add` [pipe_add], `sweep_cut` [pipe_cut];
  path checks in `crates/cad-lang/src/path3.rs`; `Kernel::sweep` (MakePipeShell, build123d
  settings) and `Kernel::farthest_distance` (profile reach, 1024 samples per edge).
- Checks: 25 language + 1 CLI + golden `tube_elbow_plate` (build123d, V = 7839.439192 =
  7200 + 5π(25 + 5π)). 24 failed first on the `todo!()` stub; `open_profile_is_an_error`
  passed by design (the unclosed polyline fails first).
- test-fix d0126a6: two checks were wrong (profile off the path start; an "off-tangent" arc
  that was tangent). Proof in the journal.
- Review: 2 minor findings, both confirmed and fixed (misplaced doc comment; test-fix proof
  belongs in the journal).
- Limits: the reach is measured from the path start, so a profile placed off the path is
  checked conservatively; no splines or helices in a path; a closed path is left to the
  validity check.
