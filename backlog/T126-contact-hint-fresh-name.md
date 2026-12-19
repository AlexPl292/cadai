---
id: T126
title: The tangent-contact fillet hint names a variable that is not in use
status: ready
priority: 3
depends: []
---

## Goal
When a fillet runs into a tangent contact made by an earlier fillet, the hint (T087,
`crates/cad-lang/src/eval.rs`, "Round those edges before ...") always writes its example
as `o = (<those edges>).fillet(2)`, then "{maker} on `o` instead". If the earlier fillet
is itself named `o`, the hint reads "Round those edges before `o`: ... (e.g.
`o = (<those edges>).fillet(2)` ...), then `o` on `o` instead", which is nonsense for the
agent. Seen in the dry run of ModelMania 2018 Phase 2, where the first staged fillet was
`o` (as an earlier hint suggested). The same fixed name is in the "Split `...`" variant.

## Acceptance criteria
- In both variants of the tangent-contact hint, the example variable is a name that no
  variable of the program uses at that statement: `o` if free, else `o2`, `o3`, ... (the
  first free one). The text after it ("then `<maker>` on `<name>`") uses the same name.
- A check with the earlier fillet named `o`: the hint has no "`o` on `o`", and its
  example name is `o2`.
- A check where `o` is free: the hint text is unchanged from today (regression guard;
  assert the substring with `o` that the base commit gives).
- Any other hint in `eval.rs` that writes a fixed example name `o = ` or `a = ` for a
  new statement uses the same rule (list them in Research; the mixed-loop hint of T124
  writes `a = `).

## Research
Filled in phase 2.
