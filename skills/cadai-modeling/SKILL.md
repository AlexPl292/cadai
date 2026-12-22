---
name: cadai-modeling
description: Build an exact solid part with cadai. Use when you model a mechanical part in the cadai .cad language, from a text description or sizes, and need the modeling loop (write, eval, read the observation, preview, fix), the language essentials, selectors and fixes for common errors.
license: LGPL-2.1-only
---

# Modeling with cadai

A `.cad` file is a feature history: one assignment per line, `#` comments. mm and degrees.

## Loop

1. Write the whole model; bind the final part to `result`. Known sizes, volume or mass first, as checks at the end: `material(result, "steel")`, `expect(result, bbox=[80, 50, 12], mass=367, tol=0.01)` (no `name =`; tol relative).
2. `cad eval part.cad` (MCP `eval`). The observation: validity, `volume`, `area`, `mass`, `bbox`, face kinds, `features` (faces per statement; 0 = no-op), `expect ok` or `expect FAILED` with the diff. Without `expect`, check `bbox` and volume by hand. A `warning:` names a no-op step or a retried boolean.
3. Preview (`cad export part.cad view.png --view sheet`) only when the observation cannot confirm it: no `expect` with known sizes, `expect FAILED`, or a position the numbers do not show. `expect ok` on the given sizes: done without a preview.
4. Fix the first problem only. A failed eval changes nothing; read the `Hint:`.
5. Details: `cad spec polyline sweep` (any functions; MCP `spec` `topic=`). Tagged faces and edges: `cad inspect part.cad`; some: `--select 'edges("|Z")'`. `--part NAME` (also `eval`, `export`) skips later lines.

## Language card

```
t = 8
plate = box(60, 40, t).edges("|Z").fillet(5)     # box corner at origin; center=true
boss = plate.pad(circle(10, at=[30, 20], plane=plate.face(">Z")), 12)
bore = boss.hole(boss.face(">Z"), at=[30, 20, t + 12], diameter=8, through=true, cbore_diameter=14, cbore_depth=5)
result = bore.edges(">Z", created_by=boss).chamfer(1)
```

- `a.f(x)` = `f(a, x)`; keywords last; lists index like Python (`p[1][0]`, `v[-1]`).
- Solids: `box`, `cylinder(r, h)` (axis Z from z 0), `cone(r1, r2, h)`, `sphere(r)`. `a + b`, `a - b`, `a & b`. Union of parts that do not touch fails; disjoint tools: `part - group([h1, h2])`.
- Move: `.move(x, y, z)`, `.rotate(a, axis=X, origin=[..])`, `mirror(part, YZ)`, `half.mirror(YZ, keep=true)`. Profiles too: `profile.move(..)`, `profile.rotate(90, X)`, `profile.mirror(XY)`.
- Copies: `pattern_linear(tool, X, count, spacing)`, `pattern_circular(tool, count, axis=Z)`; cut once: `plate - bolt.pattern_circular(6)`.
- Profiles (`plane=XY` default; `XZ`, `XY.offset(5)`, `plane(origin=, normal=)`, a planar face): `rect(w, h, at=)` (`at`: centre), `circle`, `polygon`, `polyline([.., arc(through, to), spline(points, tangents=[a, b])])` (`radius_arc(to, r)`: r > 0 counterclockwise, `large=true` over 180°; `tangent_arc(to)`; `polyline([[0, 0], [30, 0], radius_arc([30, 20], 10), [0, 20], [0, 0]])`), `slot(len, w)`, `slot_center(dist, w)`, `ellipse(rx, ry, at=, angle=)`, `regular_polygon(d, sides)`, `hull([circle(20), circle(8, at=[80, 0])])`, `outline(face)`, `offset2d(p, d)`. Booleans: profile + profile (also apart), `-`, `&`; corners: `fillet2d(p, r)`, one: `at=[x, y]`.
- Profile to solid: `extrude`, `pad` (add), `pocket` (cut, depth or `through=true`), `revolve`/`revolution`/`groove` (half section on `XZ`, about Z), `sweep(profile, path3d([...]))`, `sweep_add(part, profile, path)`, `sweep_cut(...)`, `loft([p1, p2])`, `loft_add(part, profiles)`, `loft_cut(...)`.
- Rib, web, gusset (drafted, bent): `rib(part, [[0, 30], [40, 30], tangent_arc([60, 20]), [100, 20]], 3, plane=XZ, direction=[0, -1])`, `draft=4`; never trimmed extrusions or lofts.
- Finish: `fillet`, `chamfer`, `shell(faces, t)`, `face.full_round()` (`full_round(part, face)`: R = half width).
- Holes: `hole(face, at, diameter, depth=)` or `through=true`; counterbore `cbore_diameter=`, `cbore_depth=`; countersink `csk_diameter=`, `csk_angle=` (82).
- Threads (M2–M24): `shaft.thread("M6", 10)`, `nut.thread("M8x1", 8, external=false)`, `threaded_rod("M6", 20)`.
- Draft: `part.faces("#Z").draft(5, XY)`; round walls with `type="cylinder"`. Draft before fillets.

## Selectors

- `face(...)` exactly one; `faces(...)`, `edges(...)` one or more; all filters hold. Edges of a face: `part.face(">Z").edges()`.
- `">Z"` / `"<Z"` farthest; `"+Z"` planar faces facing +Z; `"|Z"` parallel; `"#Z"` perpendicular; `"%CIRCLE"`, `type="cylinder"`.
- `created_by=boss`: what `boss` made; survives edits. `radius=`, `min_length=`, `min_area=`, `min_x=` .. `max_z=` (centre).
- On one part: selection + selection, `-`, `&`: `part.edges() - part.edges(created_by=bore)`.

## Strategy

- Sizes in variables at the top; largest body first, fillets and chamfers last.
- Repeat and symmetry: pattern and mirror, never copied lines or trig by hand.

## On demand

- A fillet, shell or draft fails (tangent junction, sliver face, cut face on the same plane, "all edges R2"): [references/fillets.md](references/fillets.md).
- Sweep, loft, spline, full round, profile transforms: [references/features.md](references/features.md).
- Other errors: [references/errors.md](references/errors.md).
- Read a file: `cad skills show cadai-modeling references/fillets.md` (MCP `spec` `skill=`, `file=`).
