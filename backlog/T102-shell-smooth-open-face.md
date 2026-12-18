---
id: T102
title: Shell opens a face that joins its neighbours smoothly
status: done
priority: 2
depends: []
---

## Goal
`shell` fails at every thickness when an open face joins a kept face along a smooth
(tangent) edge: a rounded box opened at a side, a box with rounded top edges opened at the
top, a cylinder with a rounded top opened at the top. Other CAD systems shell these (the
rim follows the round). This is a common modelling step (enclosures, cups, knobs). Today
the agent gets an error and must cut the cavity by hand.

Probes (OCCT 7.9.3, `BRepOffsetAPI_MakeThickSolid`, join Arc): rounded box R4 opened at
`<Y`, t = 1, 2, 3.9, 4 fail ("not one hollow solid"); R4.5 t 4 fails; box with all edges R5
opened at `>Z` t 2 fails (invalid); cylinder R10 × 20 with a R3 top round opened at `>Z`
t 1 fails (invalid).

## Acceptance criteria
Reproducers, each a valid solid with the analytic volume (within 1e-6 relative):
```
b = extrude(rect(60, 40, center=true).fillet2d(5), 20)
result = b.shell(b.faces("<Y"), 2)
```
Rounds R5 > t: the cavity is the inward offset (inner corners R3), open through y = −20.
Derive the volume in Research (outer 20·(2400 − (4 − π)·25) minus the cavity: offset
profile 56 × 36 with R3 corners, its −Y part extended to y = −20, × height 16).
```
b = extrude(rect(60, 40, center=true).fillet2d(4), 20)
result = b.shell(b.faces("<Y"), 4)
```
Rounds R4 = t: V = 20·(2400 − (4 − π)·16) − 52·36·12 = 25261.3096 (the T099 way-out).
```
c = cylinder(10, 20)
d = c.fillet(c.edges(">Z"), 3)
result = d.shell(d.faces(">Z"), 1)
```
Derive the volume in Research (Pappus for the round and its offset R2).
- Negative: a shell that still fails names the smooth edge (T099 message), not "too large".
- No regression: the T097 and T099 checks stay green.

## Research
Chosen: a third fallback in the kernel `shell`, run only when an open face joins a kept
face smoothly and the plain shell and the small-round fallback (T097) gave no hollow
solid. Shell = part − cavity. Cavity = inward offset (`BRepOffsetAPI_MakeOffsetShape`,
join Arc) of the closed part ∪ for each open face, the prism of its inner image run out
2t along the face normal (outside the part beyond the face). Convex rounds r ≤ t are
defeatured before the offset: the inward offset of such a round is the sharp corner of
its neighbours' offsets. Faces of the cavity carry the shell tag.
- Image of the open face: planar offset faces on the face plane moved t inward with the
  same normal. `MakeOffsetShape::Modified(open face)` is empty in OCCT 7.9.3 (probed).
- The offset of a cylinder part comes as a closed shell, not a solid (BOP refuses it:
  `BOPAlgo_AlertBOPNotAllowed`) → made a solid with `BRepBuilderAPI_MakeSolid`.
- Base defect found: case 1 (R5, t 2) gives no error on the base, it returns the part
  unchanged (volume 47570.79632679486 = outer). `is_hollow_of` (1e-9) and the Rust check
  (`volume < before`) accept the noise. Both now require a drop of 1e-6 relative.
Rejected:
- Split the open face at its smooth edges: the offset still meets the same tangent join.
- Translate the open face inward instead of finding its image: wrong at sharp convex
  neighbours (the prism would cut the side walls).
- Non-planar open faces: no clear prism direction; they keep the error (negative check:
  the torus of a rounded cylinder top).

Volumes (analytic):
- Case 1: outer 20·(2400 − (4 − π)·25); offset 56 × 36 × 16 with R3 corners
  16·(56·36 − (4 − π)·9); prism of the image (x ±25, z 2..18, the face spans the same x as
  the open face since the corner centres are at x ±25) from y −18 to −20: 50·2·16.
  V = 13838.40698467796. ("−Y part extended" read as the image of the open face, not the
  whole −Y half: a 56 wide prism would cut through the R5 wall at x 25..28.)
- Case 2: 25261.30964914873 (task text).
- Case 3: outer π·100·17 + π·49·3 + 2π(7 + 4/π)(9π/4) (Pappus, quarter disc R3, centroid
  4r/(3π)); cavity π·81·16 + π·49·2 + 2π(7 + 8/(3π))·π + π·49 (prism z 19..20).
  V = 1481.715016014813.
- Prototype probes (all valid, one solid): case 1 13838.406984678, case 2 25261.309649149,
  case 3 1481.715016015; R4 t 1 7256.37 (analytic 7256.4), R4.5 t 4 25238.9 (analytic
  25239.0), all edges R5 `>Z` t 2 valid, R5 `<Y` + `>Z` t 2 valid. R5 `<Y` t 10 (2t =
  height) still fails.
- The T099 check `open_face_joined_smoothly_to_a_round_is_named` uses case 2 as its failing
  input; T102 requires it to succeed. `test-fix` commit moves it to the torus open face.
- Error text: "at any thickness" becomes false; it now says the shell opens such a face
  only if it is planar and the inward offset works at this thickness.

## Result
- Built: kernel `shell` fallback `shell_by_cavity` (C++), run when an open face joins a
  kept face smoothly and the plain shell and the T097 fallback fail. Part − (inward offset
  of the closed part, convex rounds r ≤ t defeatured first, ∪ prisms of the open faces'
  inner images that overlap the open face). Cavity faces carry the shell tag. Shared
  `tag_new_faces` helper.
- Base defect fixed: a shell that left the part unchanged (case 1 on the base) passed as
  "hollow"; the C++ and Rust checks now need a 1e-6 relative volume drop.
- Numbers: case 1 13838.406984678, case 2 25261.309649149, case 3 1481.715016015 (analytic
  within ~1e-12).
- Checks: bf22f0e (4 tests, red first), test-fix 10dbccf (T099 check input → torus open
  face), review check ec31c55 (coplanar kept face stays closed, red first).
- Known limits: non-planar open faces with a smooth join still fail (error names the join,
  hint: cavity cut). A thickness that collapses the inward offset (R5 box `<Y`, t 10) still
  fails with the smooth-join text, not "too large".
