---
name: cadai-from-drawing
description: Turn a dimensioned engineering drawing into a cadai .cad model and check it. Use when you get drawing views (images or a PDF) with dimensions, need the mass or volume of the part for a given material, or must apply a design change to an existing model by editing its history.
license: LGPL-2.1-only
---

# From a drawing to a cadai model

Use with `cadai-modeling` (loop, language, selectors).

1. Read first: views and projection (third angle: top view above the front view), units, material, `TYP`, `n X`, `EQ SP`. List the features with sizes before the first line. A missing size: derive it from others, else the simplest value that fits; note the choice in a comment.
   Write the checks first, from the drawing: `material(result, "AISI 1020")` and `expect(result, bbox=[overall sizes], mass=given mass)`, and key dimensions: `expect(distance(result.face(type="cylinder", max_x=30), result.face("<X")), 20)` (hole axis to edge); every eval then reports them.
2. Inch drawings: `u = 25.4` and every size as `2 * u`; the volume is then in mm³.
3. Origin where the drawing measures from. Axes once, in a comment: front view = X right, Z up; top view = X right, Y back. Round parts: half profile on `XZ`, `revolve`.
   Arcs in a profile: an `R` between known end points → `radius_arc(to, r)`; an arc that continues a side tangentially → `tangent_arc(to)`; a corner blend → `fillet2d(p, r)`; an arc tangent to two circles (bosses joined by an R arc) → `hull([circle(r1), circle(r2, at=[x, y])], radius=R)`. Never compute an arc middle point by hand. Other tangent points and centres: compute them in the program (`sqrt`, `atan2`, full precision), never paste rounded decimals.
   A rib, web or gusset (also drafted, also along a bent or sloped edge) → one `rib(part, edge, t, plane=XZ, draft=a, direction=[0, -1])`; never trimmed extrusions, lofts or hand `tan`.
4. Model in machining order, driving sizes as variables with the drawing's names; `created_by=` selectors so a size change keeps the fillets.
5. Check: `bbox` against the overall sizes; `--view sheet` preview against each view; count holes and fillets; `cad inspect` radii against every `Ø` and `R`.
6. Mass: with `material(...)` the observation shows `mass ... g` (volume mm³ × density g/cm³ / 1000); other materials: `material(result, density=7.85)`.
7. A design change (Phase 2): copy to a new file, change the variables, add or remove whole statements; never stack a second body on the old one. The volume change must match the edit.
