---
id: T111
title: A shell that fails at rounds meeting sharp corners names the corners, not tangent contacts
status: in-progress
priority: 1
depends: []
---

## Goal
A moulded cover (drafted walls, sphere top, a raised drafted plateau, R5 step rounds, sharp
vertical corners) cannot be shelled: OCCT's `BRepOffsetAPI_MakeThickSolid` fails, in cadai
(OCCT 7.9.3) and in the oracle (OCP 8.0.1: `gp_Sphere::SetRadius() - radius should be >= 0`).
cadai's error then says the part has 24 "tangent contacts" (two faces touching with the same
normal) and hints at a cavity cut with `offset2d`. Both are wrong for this part: the named
points include sharp corners where a drafted plane meets a drafted cone at about 34°, and a
cavity cut from an offset outline cannot follow a drafted, sphere-topped body. What works:
round the sharp corner edges (R8) before the R5 step rounds; then the shell succeeds in both
OCCT versions. An agent that follows today's hint wastes its turns.

Found in a dry run of ModelMania 2004 Phase 1 (dimensions changed below; the dry-run model is
not committed).

## Acceptance criteria
Reproducer R (fails today with the tangent-contact diagnosis):
```
plan = rect(100, 80).move(-50, -80, 0) & circle(60, at=[0, -20])
inner = rect(56, 60).move(-28, -60, 0) & circle(40, at=[0, -20])
b0 = extrude(plan, 60)
b1 = b0.draft(b0.faces() - b0.faces("+Z") - b0.faces("-Z") - b0.faces(">Y"), 12, XY)
band = b1 & sphere(130).move(0, 0, -95)
p0 = extrude(inner, 60)
p1 = p0.draft(p0.faces() - p0.faces("+Z") - p0.faces("-Z") - p0.faces(">Y"), 12, XY)
plateau = p1 & sphere(140).move(0, 0, -95)
base = band + plateau
r6 = base.fillet(base.edges(min_z=4, min_length=12, max_y=-1) - base.edges(type="other"), 5)
part = r6.shell(r6.faces("<Z") + r6.faces(">Y"), 3)
```
Way out W (works today in cadai and in the oracle): the same with
`r10 = base.fillet(base.edges(type="other"), 8)` before the R5 round, and the R5 round on
`r10.edges(min_z=4, min_length=12, max_y=-1) - r10.edges(created_by=r10)`.
- R gives an error (or a valid hollow solid; see the last point). R has no tangent contact
  (every point where two faces share a normal is on a round's smooth seam), so the error
  does not report one.
- If R stays an error: it names the sharp edges that the rounds run into (positions), and
  says to round those edges before the rounds, or to remove the rounds that end on them.
  It does not suggest the `offset2d` cavity cut for a part whose walls are not straight
  prisms. Assert the hint text only where W proves it.
- W gives a valid single solid; its volume matches the oracle (build123d `offset` on cadai's
  STEP export of the part before the shell, `amount=-3`, openings `<Z` and `>Y` faces,
  `BRepGProp` with eps) within a relative tolerance chosen in Research from the measured
  difference between OCCT 7.9.3 and 8.0.1 on this part (dry run: 2.7e-5; write the
  provenance and the reason next to the value).
- Regression: the gate's shell tests stay green (tangent-contact checks of T074, T089, T090
  still name their real contacts).

## Research
- R changed in Research: the planned R rounded the 4 corner edges R5 together with the step
  edges (its selection included them). The version above keeps the corners sharp, as the Goal
  says (and as in the dry run); it fails the same way in both OCCT versions.
- Cause of the false contacts: `tangent_contacts` groups the faces at a vertex through smooth
  edges (`BRepLib::ContinuityOfFaces`, 1e-5 rad). Fillet seams on drafted or sphere faces are
  approximations: their tangency error is between 1e-3 and 1e-2 rad (measured on the STEP,
  OCP), so they count as sharp, and the fillet face and its neighbour share a normal within
  1e-3 at the seam's end vertex → "contact". Fix: group with 1e-2 rad (0.57°). A real contact
  (boss tangent to a face) has no edge between the two faces at that vertex, so the looser
  grouping does not hide it.
- New shell obstacle `RoundsEndAtSharpEdges`: sharp edges (not on an open face) with a vertex
  on a round face (a non-planar face with two or more smooth edges at 1e-2 rad) that does not
  own the edge. It is the cause only if the shell of the part with those round faces removed
  (`BRepAlgoAPI_Defeaturing`) works; otherwise no claim. Hint: round those edges first, in
  their own statement, with a radius larger than the rounds (W: R8 before R5).
- Way out radii (cadai, release): corners R3 first → the R5 round then fails; R5 first → shell
  works in 103 s; R8 first → 15 s. The slowness is a follow-up task, not this one.
- Oracle: build123d cannot build W (the R8 corner fillet fails in OCP 8.0.1), so W's shell
  is measured on cadai's STEP export of the part before the shell
  (`tests/oracle/shell_round_ends.py`): measure.py 33124.64796989072; `BRepGProp` eps 1e-7 /
  1e-9 / 1e-11: 33124.02997 / 33124.02994 / 33124.02996. The two integrators differ by 1.9e-5
  on the same shape (offset faces); cadai's shell of that part measures 33124.92984 (BRepGProp,
  1e-9), 2.7e-5 from the oracle; per-face areas differ in both directions by up to 0.2 mm²
  (approximated offsets of fillet B-splines in OCCT 7.9.3 vs 8.0.1). Tolerance 1e-4 relative.
- Rejected: a cavity-cut hint (cannot follow drafted, sphere-topped walls); shelling before
  the rounds (gives sharp inner corners: another part).

## Result
Filled when closing.
