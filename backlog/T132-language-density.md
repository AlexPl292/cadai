---
id: T132
title: Language density - fewer tokens per part than build123d, familiar vocabulary
status: done
priority: 2
depends: [T131]
---

## Goal
The owner asks: make the cadai language denser (fewer tokens per part), or reuse an existing
typed language the model already knows, so the model does not have to learn cadai.
cadai is already a Python-expression subset; the unknown part for a model is mostly the
vocabulary (function names, argument names, selectors). Decide with numbers.

## Acceptance criteria
- Corpus: every golden part in `evals/parts/*` has `model.cad` (cadai) and `oracle.py`
  (build123d). Count tokens of both with the T131 tokenizer proxy; write a table per part and
  totals in Research.
- Compare at least these options on the same corpus (hand-write a few parts in each, or
  estimate from the grammar): (a) cadai today; (b) cadai with build123d/CadQuery names where
  cadai differs (aliases already exist — measure the main names); (c) a denser cadai (short
  positional forms, method chains, defaults); (d) reuse of an existing language as-is (a
  build123d Python subset run in a sandbox, OpenSCAD, CadQuery). For (d), weigh: model prior
  knowledge, sandboxing (no arbitrary Python), GBNF / constrained decoding, error positions.
- Decision in Research with the numbers. Then implement the chosen changes that are small
  (aliases, defaults, shorter forms) with checks; split big ones into new tasks (rule 8).
- Target, checked in the gate: total tokens of the corpus in cadai ≤ 0.8 × build123d.
- No change may break existing `.cad` files without a migration of all golden parts.

## Research
Proxy: characters / 4 (T131) over the code a model writes: comment lines, blank lines and
trailing comments dropped, Python imports kept. Computed by `evals/tests/language_density.rs`
(`cargo test -p cad-evals --test language_density -- --nocapture` prints the table).

### (a) cadai today vs build123d, 25 golden parts

| part | cadai | build123d | ratio |
|---|---|---|---|
| bolt_circle_plate | 34 | 51 | 0.67 |
| chamfered_block | 16 | 39 | 0.41 |
| drafted_box | 16 | 46 | 0.35 |
| drafted_pocket | 40 | 80 | 0.50 |
| face_sketch_block | 71 | 92 | 0.77 |
| fillet2d_y_bracket | 128 | 161 | 0.80 |
| filleted_plate | 31 | 68 | 0.46 |
| flanged_bushing | 29 | 60 | 0.48 |
| full_round_rib | 49 | 142 | 0.35 |
| hex_slot_clamp | 86 | 183 | 0.47 |
| hole_plate | 100 | 159 | 0.63 |
| hull_lever_arm | 29 | 83 | 0.35 |
| l_bracket | 74 | 96 | 0.77 |
| mirrored_bracket | 39 | 78 | 0.50 |
| offset_pocket_link | 40 | 105 | 0.38 |
| pipe_elbow | 31 | 48 | 0.65 |
| plate_with_holes | 27 | 55 | 0.49 |
| rounded_block | 21 | 35 | 0.60 |
| shelled_box | 25 | 61 | 0.41 |
| slot_plate | 61 | 83 | 0.73 |
| slot_row_plate | 60 | 69 | 0.87 |
| spline_emboss_plate | 50 | 124 | 0.40 |
| square_round_transition | 60 | 97 | 0.62 |
| stepped_shaft | 41 | 80 | 0.51 |
| tube_elbow_plate | 66 | 141 | 0.47 |
| **total** | **1224** | **2236** | **0.547** |

Without the import statements (multi-line `from build123d import (...)` blocks included)
build123d is 7018 chars (1755 tokens): ratio 0.70. The target 0.8 is met already, with or
without imports.

### (b) build123d / CadQuery names
Builtin lookup is case-insensitive and has aliases (`Box`, `Cylinder`, `Cone`, `Sphere`, `cut`,
`fuse`, `Polyline`, `rot`, ...). The canonical cadai names that have a
build123d counterpart are the same word (`box`, `cylinder`, `cone`, `sphere`, `extrude`,
`revolve`, `sweep`, `loft`, `fillet`, `chamfer`, `mirror`, `offset`): renaming them changes 0
chars. The other cadai names (`pocket`, `pad`, `groove`, `hole`, `move`) map to longer build123d
forms (`extrude(..., mode=Mode.SUBTRACT)`, `Pos(x, y, z) *`); renaming would add chars. No
change.

### (c) denser cadai
Largest named-argument costs in the corpus: `plane=` ×24, `at=` ×23, `through=true` ×8:
≈ 310 chars ≈ 78 tokens = 6 % of the corpus. Positional forms would save at most that, and
cost clear error positions and unambiguous calls (`circle(3, [0, 20], YZ)` is easy to misorder).
Method chains already exist (`b.edges("|Z").fillet(5)`). Rejected: 6 % gain for a real risk of
silent wrong placement.

### (d) reuse an existing language as-is
Hand-written on 4 parts (chamfered_block, l_bracket, plate_with_holes, shelled_box), same proxy:
- CadQuery: 169 tokens vs cadai 142 (cadai 0.84×). Model prior is strong, but it is Python:
  sandboxing needs a restricted interpreter, no GBNF, error positions are Python tracebacks.
- build123d subset: 1.83× cadai on the full corpus; same sandbox/GBNF/error problems.
- OpenSCAD (2 parts: plate_with_holes, l_bracket): 85 vs cadai 101 tokens, but it has no
  fillet, chamfer, shell, draft, face/edge selection, sweep or loft: 7 parts use the first group
  (chamfered_block, drafted_box, drafted_pocket, fillet2d_y_bracket, filleted_plate,
  full_round_rib, shelled_box), 3 more the second (spline_emboss_plate,
  square_round_transition, tube_elbow_plate): 10 of 25 have no native form. Mesh kernel, no
  B-Rep. Rejected.

Per part (tokens, same proxy):

| part | cadai | CadQuery | OpenSCAD |
|---|---|---|---|
| chamfered_block | 16 | 27 | – |
| l_bracket | 74 | 69 | 60 |
| plate_with_holes | 27 | 41 | 25 |
| shelled_box | 25 | 32 | – |

The hand-written versions:

```python
# chamfered_block
import cadquery as cq
result = cq.Workplane("XY").box(30, 20, 10, centered=False).edges(">Z").chamfer(2)
# l_bracket
import cadquery as cq
b = cq.Workplane("XZ").polyline([(0, 0), (40, 0), (40, 5), (5, 5), (5, 30), (0, 30)]).close().extrude(10, both=True)
b = b.cut(cq.Workplane("YZ").center(0, 20).circle(3).extrude(5))
result = b.cut(cq.Workplane("XY").center(25, 0).circle(4).extrude(5))
# plate_with_holes
import cadquery as cq
result = cq.Workplane("XY").box(40, 20, 5, centered=False).faces(">Z").workplane(origin=(0, 0, 5)).pushPoints([(10, 10), (30, 10)]).hole(6)
# shelled_box
import cadquery as cq
result = cq.Workplane("XY").box(60, 40, 25, centered=False).edges("|Z").fillet(5).faces(">Z").shell(-2)
```

```openscad
// plate_with_holes
difference() { cube([40, 20, 5]); for (x = [10, 30]) translate([x, 10, 0]) cylinder(r=3, h=5); }
// l_bracket
difference() {
  rotate([90, 0, 0]) linear_extrude(20, center=true) polygon([[0, 0], [40, 0], [40, 5], [5, 5], [5, 30], [0, 30]]);
  translate([0, 0, 20]) rotate([0, 90, 0]) cylinder(r=3, h=5);
  translate([25, 0, 0]) cylinder(r=4, h=5);
}
```

### Decision
Keep cadai's language unchanged. It is 0.55× build123d already, and the paired bench shows
output tokens at 1.01× and input tokens at 1.19–1.41× build123d: the token gap is input
(documentation read, observations, repeated context), not the code the model writes. Those
levers have their own tasks (token budget T131 done; fewer turns, token trace, tool-call count
are open). The gate check guards the density target against regressions. No syntax change, so
no golden part migrates.

## Result
- Measured: the golden corpus in cadai is 1224 tokens vs 2236 in build123d (0.547; 0.70
  without Python imports). CadQuery on 4 parts: cadai 0.84×. Target 0.8 met before any change.
- Decision: no language change. The bench token gap is input tokens (1.19–1.41×), output tokens
  are 1.01×; the code the model writes is not the lever.
- Built: `evals/tests/language_density.rs` (in the gate): corpus completeness, density ≤ 0.8,
  comment stripping that keeps `#` and escaped quotes inside strings.
- Limits: chars/4 is a proxy, not a real tokenizer; the corpus is the 25 golden parts only
  (no ModelMania-sized models); the CadQuery/OpenSCAD comparison covers 4 and 2 parts.
