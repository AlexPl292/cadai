---
name: cadai-modeling
description: Build an exact solid part with cadai. Use when you model a mechanical part in the cadai .cad language, from a text description or sizes, and need the modeling loop (write, eval, read the observation, preview, fix), the language essentials, selectors and fixes for common errors.
license: LGPL-2.1-only
---

# Modeling with cadai

A `.cad` file is a feature history: one assignment per line, `#` comments. mm and degrees.

## Loop

1. Write the whole model; bind the final part to `result`. Known sizes, volume or mass first, as checks at the end: `material(result, "steel")`, `expect(result, bbox=[80, 50, 12], mass=367, tol=0.01)` (no `name =`; tol relative).
2. `cad eval part.cad` (MCP `eval`). The observation: validity, `volume`, `area`, `mass` (with a material), `bbox`, face kinds, `features` (faces each statement made; 0 = the step did nothing), `expect ok: ...` or `expect FAILED ...` with the diff. Without `expect`, check `bbox` and the volume against a hand estimate. A `warning:` names a no-op step or a retried boolean.
3. Preview (`cad export part.cad view.png --view sheet`) only when the observation cannot confirm the part: no `expect` with known sizes, `expect FAILED`, or a feature whose position the numbers do not show. `expect ok` on the given sizes: done without a preview.
4. Fix the first problem only; repeat. A failed eval changes nothing; read its `Hint:` first.
5. Details of functions: `cad spec <function>...`, several in one call (e.g. `cad spec polyline sweep`; MCP `spec` `topic=`). Faces and edges with tags: `cad inspect part.cad`; only some: `cad inspect part.cad --select 'edges("|Z")'` (`--part NAME` for another part).

## Language card

```
t = 8
plate = box(60, 40, t).edges("|Z").fillet(5)     # box corner at origin; center=true
boss = plate.pad(circle(10, at=[30, 20], plane=plate.face(">Z")), 12)
bore = boss.hole(boss.face(">Z"), at=[30, 20, t + 12], diameter=8, through=true, cbore_diameter=14, cbore_depth=5)
result = bore.edges(">Z", created_by=boss).chamfer(1)
```

- `a.f(x)` = `f(a, x)`; keywords last; lists index like Python (`p[1][0]`, `v[-1]`).
- Solids: `box`, `cylinder(r, h)` (axis Z from z 0), `cone(r1, r2, h)`, `sphere(r)`. `a + b`, `a - b`, `a & b`. A union of parts that do not touch is an error; disjoint tools: `part - group([h1, h2])`.
- Move: `.move(x, y, z)`, `.rotate(a, axis=X, origin=[..])`, `mirror(part, YZ)`, `half.mirror(YZ, keep=true)`. Profiles too: `profile.move(..)`, `profile.rotate(90, X)`, `profile.mirror(XY)`.
- Copies: `pattern_linear(tool, X, count, spacing)`, `pattern_circular(tool, count, angle=360, axis=Z)`; cut once: `plate - bolt.pattern_circular(6)`.
- Profiles (`plane=XY` default; `XZ`, `XY.offset(5)`, `plane(origin=, normal=)`, a planar face): `rect`, `circle`, `polygon`, `polyline([.., arc(through, to), spline(points, tangents=[a, b])])`, `slot(len, w)`, `slot_center(dist, w)`, `ellipse(rx, ry, at=, angle=)`, `regular_polygon(d, sides)`, `hull([circle(20), circle(8, at=[80, 0])])` (no trig), `outline(face)`, `offset2d(p, d)`. Sketch booleans: profile + profile, `-`, `&`; corners: `fillet2d(p, r)` or `fillet2d(p, r, at=[x, y])`.
- Profile to solid: `extrude`, `pad` (add), `pocket` (cut, depth or `through=true`), `revolve`/`revolution`/`groove` (half section on `XZ`, about Z), `sweep(profile, path3d([...]))`, `sweep_add(part, profile, path)`, `sweep_cut(...)`, `loft([p1, p2])`, `loft_add(part, profiles)`, `loft_cut(...)`.
- Rib, web, gusset (no hand-built side tools): `rib(part, [[0, 30], [50, 30]], 3, plane=XZ, draft=2)`.
- Finish: `fillet`, `chamfer`, `shell(faces, t)`, `face.full_round()` (`full_round(part, face)`: R = half width).
- Holes: `hole(face, at, diameter, depth=)` or `through=true`; counterbore `cbore_diameter=`, `cbore_depth=`; countersink `csk_diameter=`, `csk_angle=` (82).
- Threads (M2–M24): `shaft.thread("M6", 10)`, `nut.thread("M8x1", 8, external=false)`, `threaded_rod("M6", 20)`.
- Draft: `part.faces("#Z").draft(5, XY)`; round walls with `type="cylinder"`. Draft before fillets.

## Selectors

- `face(...)` exactly one; `faces(...)`, `edges(...)` one or more. All filters must hold.
- `">Z"` / `"<Z"` farthest; `"+Z"` planar faces facing +Z; `"|Z"` parallel; `"#Z"` perpendicular; `"%CIRCLE"`, `type="cylinder"`.
- `created_by=boss`: what statement `boss` made; survives size changes. Ranges: `radius=`, `min_length=`, `min_area=`, `min_x=` .. `max_z=` (centre).
- Set ops on one part: selection + selection, `-`, `&`. All edges but the bore: `part.edges() - part.edges(created_by=bore)`.

## Strategy

- Driving sizes in variables at the top. Largest simple body first, one feature per line, fillets and chamfers last.
- Repeat and symmetry by pattern and mirror, never by copied lines or trig by hand.

## On demand

- A fillet, shell or draft fails (tangent junction, sliver face, cut face on the same plane, "all edges R2"): [references/fillets.md](references/fillets.md).
- Sweep, loft, spline, full round, profile transforms in detail: [references/features.md](references/features.md).
- Other errors: [references/errors.md](references/errors.md).
- Read a file: `cad skills show cadai-modeling references/fillets.md` (MCP `spec` `skill=`, `file=`).
