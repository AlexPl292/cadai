---
name: cadai-modeling
description: Build an exact solid part with cadai. Use when you model a mechanical part in the cadai .cad language, from a text description or sizes, and need the modeling loop (write, eval, read the observation, preview, fix), the language essentials, selectors and fixes for common errors.
license: LGPL-2.1-only
---

# Modeling with cadai

A part is a text file (`*.cad`): one assignment per line, a feature history.
cadai evaluates the whole file each time and gives back a short observation.
Units are millimetres; angles are degrees.

## The loop

1. Write the whole model to a file (`part.cad`). Bind the final part to `result`.
2. Evaluate: `cad eval part.cad` (MCP: tool `eval` with the full source).
3. Read the observation. Compare every line with what you expect:
   ```
   part `result`: valid, 1 solid
   volume 19857.7 area 7856.86
   bbox x 0..60 y 0..40 z 0..20
   faces 19 (plane 7, cylinder 10, cone 2), edges 46
   features: plate 10, boss 2, bore 1, holes 4, result 2
   ```
   - `bbox` is the fastest check of position and overall size.
   - `features` counts the faces each statement made. A count of 0 means the step did nothing useful.
   - Compute the expected volume by hand for simple parts (box `w*d*h`, cylinder `pi*r^2*h`) and compare.
4. Look at it: `cad export part.cad view.png --view sheet` (front, top, right and iso in one image). MCP: tool `export` without `path`.
5. Fix the first problem only, then go back to step 2.
6. Deliver: `cad export part.cad part.step` (or `.stl`).

An eval that fails changes nothing. The error gives line, column and a hint. Read the hint first.
Over MCP, `history` has `undo`, `checkpoint` and `restore`.

## Language essentials

```
t = 8                                   # variables and arithmetic: + - * / ( )
plate = box(60, 40, t)                  # corner at the origin; center=true to center
plate = plate.edges("|Z").fillet(5)     # a.f(x) is the same as f(a, x)
boss = plate.pad(circle(10, at=[30, 20], plane=plate.face(">Z")), 12)
bore = boss.hole(boss.face(">Z"), at=[30, 20, t + 12], diameter=12, through=true)
holes = bore.hole(bore.face("+Z", max_z=t + 1), at=[[8, 8, t], [52, 8, t], [8, 32, t], [52, 32, t]], diameter=5, through=true)
result = holes.edges(">Z", created_by=boss).chamfer(1)
```

- Solids: `box`, `cylinder(r, h)` (axis Z, from z 0), `cone(r1, r2, h)`, `sphere(r)`.
- Booleans: `a + b` union, `a - b` cut, `a & b` intersection.
- Transforms: `.move(x, y, z)`, `.rotate(angle, axis=X, origin=[...])`, `mirror(part, YZ)`; `half.mirror(YZ, keep=true)` joins a half and its image.
- Profiles move too: `profile.move(0, 0, 20)`, `profile.rotate(90, X)`, `profile.mirror(XY)` return a profile on the transformed plane. Draw a window once and pocket it from both sides: `part.pocket(win.move(0, 0, h), d)` and `part.pocket(win.mirror(XY), d)`. `profile.mirror(YZ, keep=true)` joins a half profile and its image (mirror plane perpendicular to the profile plane).
- Repeated features: build one copy, then `pattern_linear(tool, X, count, spacing)` or `pattern_circular(tool, count, angle=360, axis=Z)`, and add or cut the whole pattern: `plate - bolt.pattern_circular(6)`. Change `count` instead of writing copies by hand.
- Separate tools at irregular places (holes on faces at different heights): `a + b` of disjoint shapes is an error, so collect them with `group([hole1, hole2, hole3])` and cut once: `part - group([hole1, hole2, hole3])`.
- Profiles: `rect`, `circle`, `polygon(points)`, `polyline(points with arc(through, to))`, on a `plane`.
- Free-form outlines: a `spline(points, tangents=[start, end])` item in a `polyline` runs smoothly from the previous point through `points` (the last one is its end). Give `tangents=` equal to the direction of the neighbouring straight sides for a smooth joint: `polyline([[0, 0], [20, 0], spline([[25, 8], [0, 12]], tangents=[[1, 0], [-1, 0]]), [0, 0]])`.
- Slots and hexagons: `slot(length, width, at=, angle=)` (end to end), `slot_center(distance, width, ...)` (between the end centres), `regular_polygon(diameter, sides, at=, across_flats=false)` (one corner on local x). Counterbored slot: pocket `slot_center(8, 6.6, at=c)` through, then `slot_center(8, 11, at=c)` 6 deep. No trig points by hand.
- Combine profiles like a sketch: profile + profile (union), `-` (cut), `&` (common), all on one plane. A cut (`-`) or `&` may leave several separate regions; `extrude`, `pad` and `pocket` use them all (a pocket around a boss in one go). Round sketch corners with `fillet2d(profile, r)` (every corner) or `fillet2d(profile, r, at=[x, y])` (the nearest corner). Bosses joined by a bar with R4 blends: `extrude((circle(20) + bar + circle(12, at=[60, 0])).fillet2d(4), 8)`; no tangent points by hand.
- Index lists and vectors like Python: `p = [[0, 0], [10, 0]]` then `p[1][0]` is 10, `v[-1]` is the last item.
- Two bosses joined by lines tangent to both: `hull([circle(20), circle(8, at=[80, 0])])` (also points `[x, y]`); then cut the holes: `hull([...]) - circle(10)`. No tangent angles by hand.
- Profile from a face: `part.face(">Z").outline()` (`outline(face)`). Offset a profile in its plane: `offset2d(profile, d)` grows (d > 0) or shrinks (d < 0); `kind="intersection"` keeps sharp corners. A pocket with a 3 mm wall that follows the outline: `part.pocket(part.face(">Z").outline().offset2d(-3), 7)`.
- From profiles: `extrude`, `pad` (add), `pocket` (cut, `through=true` or a depth), `revolve`, `revolution` (add), `groove` (cut).
- Bent bars, tubes, rails: `sweep(profile, path3d([...]))` moves a profile along an open 3D path of points `[x, y, z]` and `arc(through, to)` items; `sweep_add(part, profile, path)` / `sweep_cut(...)` add or cut. Draw the profile around the path start, perpendicular to it. Joins must be tangent: a quarter bend of radius 10 from `[0, 0, 15]` (going +Z) to `[10, 0, 25]` is `arc([10 - 10 * cos(45), 0, 15 + 10 * sin(45)], [10, 0, 25])`. A bend radius must exceed the profile size.
- Transitions between cross-sections (square base to round neck, tapered arms): `loft([rect(20, 20, center=true), circle(8, plane=XY.offset(25))])` through two or more profiles in order, each on its own plane; `ruled=true` for straight faces. `loft_add(part, profiles)` / `loft_cut(part, profiles)` add or cut. No holes in the sections: loft the outline, then cut the hole.
- Finishing: `fillet`, `chamfer`, `shell(faces, thickness)`, `hole(face, at, diameter, ...)` with counterbore or countersink options.
- "All edges R2": `part.edges().fillet(2)` skips seams and smooth (tangent) edges. If it fails, the error names the edges that fail alone and with the edges they meet; leave them out, fillet the rest, then those. Edges it says "work together with the selected edges they meet" (a pocket rim) stay in one selection.
- A boss tangent to a face (a cross tube r13 with its axis 13 below the top) makes a tangent contact where fillets and `shell` fail at every size, so move it off by 0.001 (`.move(0, 0, -0.001)`) or hollow with a cavity cut `part - extrude(outline.offset2d(-t), h - t)`.
- A pocket wall that passes a hair past the tangent line of a profile fillet leaves a sliver face where the rim fillet fails at every size; move the wall onto the flat face or clearly past the line.
- An arm drawn as the hull of a boss circle has sides tangent to the boss wall: a tangent junction where the arm's top edge fillet fails at every size (a 0.001 nudge too); draw the hull circle smaller than the boss by 1% of its radius, at least 0.1: `circle(r - max(0.1, 0.01 * r), at=...)`.
- A cut that ends on the same plane as an outer face (a window cut up to an arm top that also cuts the ring wall rising from it) leaves a cut face there and a tangent junction; end the cut past the plane by at least twice the fillet radius, or fillet only the rim edges on the outer face.
- Draft: `part.faces("#Z").draft(5, XY)` tilts walls about a neutral plane (`draft(part, faces, angle, neutral_plane)`). A positive angle removes material on the plane-normal side: outer walls lean in, pocket walls lean out. `"#Z"` picks planar walls only; select round walls (bosses, bores) with `type="cylinder"`, e.g. `boss.faces(type="cylinder").draft(5, XY)`. Draft before fillets.
- Full round (rib or wall top rounded across its whole width, R = half the width): `rib_part.faces("#Y", created_by=rib, min_x=10).full_round()` or `full_round(part, part.face(">Z"))`. A fillet of both top edges with R = half the width fails; use `full_round` on the face between them. The side faces must be parallel planes, or drafted by the same angle (≤ 10°; draft first, then round); do it before fillets next to it. A "FULL ROUND" slot or window end works the same way: cut the slot with flat ends, then `slotted.face("+X", max_x=11).full_round()` on the end face; it adds a half round of R = half the slot width (the slot sides must be parallel). The round ends on the face's end neighbours, planar or cylindrical: a rib into a round boss, a window through a tube wall (`w.face(created_by=win, max_y=-10).full_round()`).
- Planes: `XY`, `XZ`, `YZ`, `offset(plane, d)`, `plane(origin=, normal=)`, or any planar face: `plane=part.face(">Z")`.
- Keyword arguments come after positional ones.

Run `cad spec` (MCP: `spec`) for the full reference with every argument and alias.

## Selectors

Select faces and edges by meaning, never by index:

- `part.face(">Z")` exactly one face (error if 0 or several); `part.faces(...)` one or more.
- `">Z"` / `"<Z"` farthest along +Z / -Z. `"+Z"` planar faces that face +Z.
- `"|Z"` parallel to Z (edges along Z; faces whose normal is along Z). `"#Z"` perpendicular.
- `"%CIRCLE"`, `type="cylinder"`: geometry type.
- `created_by=boss`: faces and edges that statement `boss` made. This stays correct when sizes change.
- Range keys: `radius=`, `min_length=`, `min_area=`, `min_x=` ... `max_z=` on the centre.

Several filters must all hold: `part.edges("%CIRCLE", ">Z", radius=6)`.
Combine selections of one part: selection + selection (union), `-` (except), `&` (both). "All edges R2 except the hole edges": `part.edges() - part.edges(created_by=bore)`, then `.fillet(2)`. Open top and bottom: `part.shell(part.faces(">Z") + part.faces("<Z"), 2)`.
To see what exists, run `cad inspect part.cad` (MCP: `inspect`): every face and edge with kind, tags, size, centre and normal.

## Strategy

- Start from the largest simple body, then add and cut features. One feature per line.
- Put every driving size in a variable at the top. A design change is then a one-line edit.
- Fillets and chamfers last: they need the final edges.
- A turned part: draw half the cross-section on `XZ` (x = radius, y = height) and `revolve` it about Z.
- A part must stay one connected solid. A union of parts that do not share a face is an error, not a silent second body.
- After each new feature, check that `volume` went up (add) or down (cut) by a plausible amount.

## When an eval fails

See [references/errors.md](references/errors.md) for the common errors and their fixes.
