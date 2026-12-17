---
id: T005
title: Model language v0 - design and parser
status: done
priority: 5
depends: [T003]
---

## Goal
A text format for a part's step-by-step feature history that LLMs write correctly on the first try.

## Acceptance criteria
- Design note in Research: compare at least Sculta-Pipe, a build123d-like Python subset, and an OpenSCAD-like syntax. Criteria: closeness to LLM training data, token count for 3 sample parts, error-recovery quality. Write the decision and the sample parts in all candidates.
- Grammar file (`grammar/`) and parser in `cad-lang`.
- Evaluator for T003 ops; named parts; numeric variables and expressions.
- Errors carry line/col and a hint; tests cover: unknown op, wrong arg count, typo with a suggestion, invalid geometry.
- The 3 eval parts from T004, written as `.cad` files, (`evals/parts/<name>/model.cad`) match their oracle `expected.json` within the suite tolerances. (Switching the eval runner to `.cad` is T011.)

## Research

Split: switching the eval runner to `.cad` moved to T011 (scope).

### Candidates and sample parts

The 3 T004 parts in each candidate. Token counts: `o200k_base` (tiktoken), comments excluded.

| Candidate | plate_with_holes | flanged_bushing | rounded_block | total |
|---|---|---|---|---|
| Sculta-Pipe | 67 | 51 | 36 | 154 |
| build123d subset | 80 | 83 | 47 | 210 |
| OpenSCAD-like | 55 | 50 | 28 | 133 |
| **cadai v0 (chosen)** | 48 | 47 | 32 | **127** |

Sculta-Pipe (source: sculta README / language reference; box placement per its `at=`/`z0=`):
```
units("mm")
plate = box(40, 20, 5, at=(20, 10, 0), z0=0)
  | cut(cyl(3, 5, z0=0), at=[(10, 10, 0), (30, 10, 0)])

bushing = cyl(12, 4, z0=0) | add(cyl(6, 16, z0=4)) | cut(cyl(3, 20, z0=0))

block = box(20, 20, 20) | intersect(sphere(13)) | rot(0, 0, 30)
```
build123d subset: the `oracle.py` files of the 3 parts (imports, `Align`, `Pos(...) *`).

OpenSCAD-like:
```
difference() { cube([40, 20, 5]); translate([10, 10, 0]) cylinder(r=3, h=5);
               translate([30, 10, 0]) cylinder(r=3, h=5); }
difference() { union() { cylinder(r=12, h=4); translate([0, 0, 4]) cylinder(r=6, h=16); }
               cylinder(r=3, h=20); }
rotate([0, 0, 30]) intersection() { cube(20, center=true); sphere(r=13); }
```
cadai v0:
```
plate = box(40, 20, 5)
hole = cylinder(3, 5)
result = plate - hole.move(10, 10, 0) - hole.move(30, 10, 0)

flange = cylinder(12, 4)
hub = cylinder(6, 16).move(0, 0, 4)
bore = cylinder(3, 20)
result = flange + hub - bore

cube = box(20, 20, 20, center=true)
result = (cube & sphere(13)).rotate(30, axis=Z)
```

### Comparison

- Closeness to training data: build123d/CadQuery Python is the most common modern CAD code, but it needs imports, `Align` tuples and `Pos() *` placement (most tokens, and LLMs mix up build123d and CadQuery APIs). OpenSCAD is very common and compact, but nested `difference() {}` blocks hide intermediate parts (no names to observe or select later). Sculta-Pipe is niche (no training data); pipes are compact for linear chains, awkward for trees (several operands).
- Tokens: cadai v0 is lowest (127); OpenSCAD close (133).
- Error recovery: statement-per-line Python syntax gives a natural error position (line/col of the call) and lets every assignment be a named, observable part. OpenSCAD block nesting makes a missing `}` or `;` far from its cause. Sculta pipes put several ops on one logical statement.

### Decision: cadai v0 = Python-expression subset

- Statements: `name = expr`, one per line; `#` comments. Every assignment is a named part or number.
- Result: the variable `result`; else the last assigned shape.
- Expressions: numbers, `+ - * /`, unary `-`, parentheses, `[x, y, z]` vectors, `true/false` (also `True/False`), constants `pi`, `X`, `Y`, `Z`; functions `sqrt`, `abs`, `min`, `max`.
- Shapes: `box(dx, dy, dz, center=false)`, `cylinder(r, h, center=false)`, `cone(r1, r2, h, center=false)`, `sphere(r)`; `move(shape, x, y, z)` or `move(shape, [x,y,z])`; `rotate(shape, angle, axis=Z, origin=[0,0,0])` (degrees); `union/difference/intersection(a, b)`; operators `+` union, `-` difference, `&` intersection on shapes.
- Method sugar: `a.f(args)` = `f(a, args)`.
- Placement default = kernel convention (box corner at origin, cylinder/cone on z=0), OpenSCAD-like; `center=true` centers on all axes. Reason: no `Align` boilerplate; matches the kernel and the eval parts. Risk: build123d habits expect centered boxes — the LLM benchmark (T009) decides if the default changes.
- Forgiving: case-insensitive function names (`Box`), aliases (`cube`→box, `cyl`→cylinder, `translate`→move, `fuse`/`add`→union, `cut`/`subtract`→difference, `intersect`/`common`→intersection), keyword aliases (`radius`/`r`, `height`/`h`, `length`/`width`).
- Errors: `LangError { line, col, message, hint }`, displayed `line L, col C: message. hint`. Typo suggestions by edit distance ≤ 2 over functions, aliases, variables and keywords. Kernel errors keep the kernel message and point at the failing call.

### Rejected options
- Parser generator (pest/lalrpop): extra dependency, worse error messages; hand-written recursive descent is ~400 lines and gives precise positions.
- Full build123d compatibility: doubles the API surface (Align, Pos, Location algebra) for no gain to an agent.
- `|` pipe syntax: no advantage over method chaining, which LLMs know from Python.

### Grammar
`grammar/cad.ebnf` (EBNF, human/LLM reference) and `grammar/cad.gbnf` (llama.cpp GBNF for constrained decoding). A test parses every `grammar/examples/*.cad` with the parser.

### Edge cases
- Shape used where a number is needed (and reverse) → type error naming the argument.
- Arithmetic `*`/`/` on shapes → error with hint (use `move`).
- Division by zero, non-finite numbers → error.
- Positional after keyword, duplicate or unknown keyword → error.
- Undefined variable (typo suggestion), use before assignment.
- Empty file / no shape → error "no shape to output".
- Trailing garbage, unclosed `(`/`[`, bad number literal → parse error with position.

## Result
- `cad-lang`: lexer, recursive-descent parser (`parse`), evaluator (`eval<K: Kernel>`) → `Model { parts, result_name }`. ~1100 lines.
- Language as decided in Research: assignments, named parts, `+ - * /`, `&`, vectors, constants, 13 built-ins with aliases, method sugar, `center=true`.
- Errors: `LangError { line, col, message, hint }`; typo suggestions (edit distance ≤ 2) for functions, names, keywords; kernel errors point at the failing call or operator.
- Expression tree depth capped at 100 (incl. operator/method chains): deep input is an error, never a stack overflow.
- `grammar/cad.ebnf` (reference + built-in list), `grammar/cad.gbnf` (constrained decoding), 4 examples in `grammar/examples/`.
- 3 eval parts as `evals/parts/*/model.cad`; they match the oracle `expected.json`.
- Checks: 36 language tests + 1 eval test, provenance analytic / oracle. Gate ~4.5 s warm.
- Known limits: GBNF is not machine-checked against a GBNF engine (T013); placement default (corner, not centered) is a bet for T009 to validate; no CLI entry yet (T008); eval runner still uses `model.rs` (T011).
