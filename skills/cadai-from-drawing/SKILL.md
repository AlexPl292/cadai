---
name: cadai-from-drawing
description: Turn a dimensioned engineering drawing into a cadai .cad model and check it. Use when you get drawing views (images or a PDF) with dimensions, need the mass or volume of the part for a given material, or must apply a design change to an existing model by editing its history.
license: LGPL-2.1-only
---

# From a drawing to a cadai model

Use this together with the `cadai-modeling` skill (the loop, the language, selectors).

## 1. Read the drawing before you model

- Find the views: front, top, right (or left), section and detail views, the isometric.
  Note the projection: third angle (US) puts the top view above the front view; first angle (ISO) puts it below.
- Units: the title block or the dimension style. Values like `.188` or `3.75` usually mean inches.
  Model in the drawing units through one variable, e.g. `u = 25.4` (inch to mm), and write every size as `2 * u`.
- Material: the title block or a note. You need its density for the mass.
- Write a short list of features with their sizes before the first line of code:
  base body, bosses, cuts, holes (diameter, depth, through), fillets (`R`), chamfers (`C` or `size x 45°`), and symmetric features.
- Dimension marks: `Ø` diameter, `R` radius, `⌴` counterbore, `⌵` countersink, `↧` depth, `n X` the feature repeats n times, `TYP` the same size everywhere it applies, `EQ SP` equal spacing.
- A size that is not on the drawing can often be derived from others (a total minus the known parts).
  If a size is missing, choose the simplest value that fits the views and write the choice in a comment.

## 2. Choose the origin and the axes

- Put the origin where the drawing measures from (a datum corner, a hole centre, an axis).
- Map the views to cadai axes once: front view = X right, Z up; top view = X right, Y back. Keep it in a comment.
- A part that is round about an axis: draw the half profile on `XZ` and `revolve` it about Z.

## 3. Model in drawing order

- Driving sizes first, as variables, with the drawing's names where it has them.
- Base body, then features in the order a machinist would make them. One feature per line.
- Use `created_by=` and `">Z"`-style selectors, so a later size change does not break the fillets.
- After each feature, eval and compare `bbox` with the overall sizes of the drawing.

## 4. Check against the drawing

- `cad export part.cad sheet.png --view sheet` and compare each view with the drawing view.
- Count the holes, slots and fillets in the preview against the drawing.
- `cad inspect part.cad` gives the radius of every cylindrical face: compare with every `Ø` and `R`.
- Check overall sizes on `bbox` in model units.

## 5. Mass and volume

The observation gives `volume` in mm³ (model units cubed).
- Mass in grams = volume in mm³ × density in g/cm³ / 1000.
- If you modelled in inches with `u = 25.4`, the volume is already in mm³.
- Pounds = grams / 453.59237. Cubic inches = mm³ / 16387.064.
- Use the density the drawing or the task gives. If only a material name is given, use the density the task's CAD system uses for that material, and say which value you used.

Report the number with its units and the density you used.

## 6. Apply a design change by editing the history

A second phase or a change request gives new sizes or new features.
- Copy the model to a new file first (`phase2.cad`), so the first result stays reproducible.
- Change the variables at the top; do not add a second body on top of the old one.
- Remove or add whole statements for removed or added features.
- Eval and check the change: the volume difference must match the change you made, roughly.
- If a selector now fails, the error lists what matches; prefer `created_by=` over position filters.
