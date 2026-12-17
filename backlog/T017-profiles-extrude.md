---
id: T017
title: 2D profiles and extrude
status: done
priority: 7
depends: [T006]
---

## Goal
Sketch-based modelling: most ModelMania parts start from a profile that is extruded.
Split from the original T006.

## Acceptance criteria
- 2D profiles: rect, circle, polygon, polyline with arcs; on a plane (XY, XZ, YZ, offset).
  (Sketch on a selected planar face: split to T020.)
- Extrude: blind (distance), through all (cut), symmetric (both sides). Extrude can add to or
  cut from a part.
- Each feature has a golden eval part with oracle values.
- Invalid profiles (open polyline, self-intersecting, zero area) give a clear error, not a panic.

## Research

Split: "on a selected planar face" moved to T020 (needs a face → plane conversion with a
deterministic local x axis; separate design question). T008 depends on T020.

Kernel (`cad-kernel`):
- `Plane { origin, x_dir, normal }`; local y = normal × x_dir (build123d `Plane` convention).
- `make_profile(plane, start, segments)`: `Segment::Line(to)` / `Segment::Arc { through, to }`
  (three-point arc, `GC_MakeArcOfCircle`), 2D points in plane coordinates. The path must end at
  `start` (closed); the kernel does not close it silently. Face = `BRepBuilderAPI_MakeFace(gp_Pln,
  wire)` + `ShapeFix_Face::FixOrientation` (as build123d `make_face`), then validity check:
  `BRepCheck_Analyzer` on a face checks wire self-intersection. Zero area: area ≤ 1e-9 rejected
  explicitly. Pre-checks in Rust: finite values, consecutive points distinct, arc points not
  collinear (else OCCT raises a bare `StdFail_NotDone`).
- `make_circle_profile(plane, center, radius)`: one full circle edge (two arcs would give two
  cylinder faces after extrude, unlike build123d).
- `extrude(profile, vector)`: `BRepPrimAPI_MakePrism`. Offsets and symmetric extrude are done
  by translating the profile first.

Language (`cad-lang`), names chosen from CadQuery/build123d/FreeCAD vocabulary:
- Planes: constants `XY`, `XZ`, `YZ` (build123d axes: XZ normal = −Y, so local y = +Z);
  `offset(plane, d)` (`XY.offset(8)`); `plane(origin, normal, x_dir)`.
- Profiles: `rect(w, h, plane=XY, center=false)` (corner at the plane origin, like `box`),
  `circle(r, at=[0, 0], plane=XY)`, `polygon(points, plane=XY)` (straight sides, closed
  automatically), `polyline(points, plane=XY)` (points and `arc(through, to)`; must end at its
  first point, so an accidentally open path is an error, not a silent closing line).
- Nested lists `[[0, 0], [10, 0], arc([12, 2], [10, 4])]` become a list value (vectors stay
  flat number lists); the grammar already allows them.
- `extrude(profile, distance, symmetric=false)` → new solid, along the plane normal; negative
  distance = opposite side; 0 is an error.
- `pad(part, profile, distance, symmetric=false)` = part ∪ extrude (FreeCAD Pad; aliases boss,
  extrude_add). `pocket(part, profile, depth, through=false, symmetric=false)` = part − extrude
  against the plane normal (FreeCAD Pocket: cuts into the material below a sketch on a top
  plane; aliases cut_extrude, extrude_cut). `through=true`: length = farthest part bbox corner
  along the cut direction + 1 (both sides with `symmetric=true`); a pocket with no part on that
  side is an error.
- The new solid and its faces/edges carry the statement name as tag (like primitives).

Rejected:
- Profiles as plain shapes (no type): `extrude(box(...))` would give an OCCT error instead of a
  clear type error, and through-all needs the plane.
- Variadic `polygon([0,0], [1,0], ...)`: needs a variadic argument binder; a list is one value.
- Auto-closing `polyline`: hides the "open polyline" mistake the criteria want reported.
- Centered `rect` default (CadQuery): inconsistent with `box`; T009 will measure what agents
  expect.

Edge cases: duplicate consecutive points, collinear arc points, bow-tie polygon, all points on
a line, open polyline, a list item that is neither a point nor an arc, a 3-number point, a
pocket that removes everything, a through pocket that misses the part, x_dir parallel to the
normal, zero normal.

## Result
- Kernel: `Plane`, `Segment`, `make_profile` (lines + three-point arcs), `make_circle_profile`,
  `extrude` (prism). Input checks in Rust (finite, zero-length pieces, collinear arcs, open path,
  repeated corner, all points collinear); self-intersection via `BRepCheck_Wire::SelfIntersect`
  in the shim. Shim user errors pass through with a `USER_ERROR:` prefix, stripped in Rust.
- Language: planes `XY`/`XZ`/`YZ`, `offset`, `plane(...)`; `rect`, `circle`, `polygon`,
  `polyline`, `arc`; `extrude`, `pad`, `pocket` (blind / through / symmetric). Lists with
  non-number items are list values that keep item positions. Grammar doc and example updated.
- Checks: 11 kernel + 25 language in the test commit, 4 language review checks; all red first.
  Eval parts `l_bracket` (V = 6500 − 125π) and `slot_plate` (V = 14080 + 576π): oracle values
  match the analytic cross-check and cadai matches the oracle incl. face/edge/vertex counts.
- Gate: green, evals 7/7.
- Known limits: sketch on a face → T020; disjoint pad/union gives 2 solids silently → T021;
  arcs only by three points (no tangent or center arcs); `rect` has its corner at the plane
  origin (T009 will show whether agents expect centered).
