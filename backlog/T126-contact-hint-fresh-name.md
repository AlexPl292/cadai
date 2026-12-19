---
id: T126
title: The tangent-contact fillet hint names a variable that is not in use
status: done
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
Hints in `eval.rs` that write a fixed example name for a new statement:
- tangent contact, "Round those edges before ..." (`o`, `on \`o\` instead`);
- tangent contact, "Split ..." (`o`, `then the first ... on \`o\``);
- sliver made by an earlier round, "Swap the order" (`o`, `on \`o\``, `o.edges(created_by=o)`);
- mixed concave/convex loop (T124, `a`, `the same selection on a`, `a.edges(...)`);
- round ending against a wall, "before that wall exists" (`o`, `o + cylinder(...)`);
- shell after rounds that end at sharp edges (T113, `c`, "make `<stmt>` round `c`
  instead", `- c.edges(created_by=c)`). Not `o`/`a`, but the same defect: with the round
  statement named `c` it read "make `c` round `c` instead". Included.

Not included: examples that only show the syntax and do not continue a program
(`v = [3, 4]`, `w = 10`, `p = XY.offset(5)`, parser `a = p + q`).

Approach: `Ev::fresh_name(base)` returns `base` if no variable in `env`, not the name of
the statement being evaluated and not a constant (`pi`, ...); else `base2`, `base3`, ...
Every hint above takes its name from it and uses it in all its places. "In use at that
statement" = the variables bound so far plus the current statement's own name (a later
statement may still rebind a name; that is the agent's next edit, not a clash).

Rejected: a long descriptive name (`rounded`) — it can also clash and changes every hint
text that the regression guards pin.

## Result
- `Ev::fresh_name(base)` in `eval.rs`: `base`, else `base2`, `base3`, ... skipping bound
  variables, the current statement's name and constants.
- 6 hints use it in every place of their example: tangent contact (both variants), sliver
  swap order, mixed concave/convex loop (`a`), round ending against a wall, shell after
  rounds that end at sharp edges (`c`).
- Checks: `crates/cad-lang/tests/hint_fresh_name.rs`, 13 tests (7 + 1 red first, 5
  regression guards green on the base). Review: no findings. Gate green, 25/25 evals.
- Limit: a name bound by a later statement of the program is not avoided (only names in
  use at the failing statement).
