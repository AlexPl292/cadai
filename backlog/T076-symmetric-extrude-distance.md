---
id: T076
title: Symmetric extrude states its distance; `both=` is not a silent alias
status: done
priority: 5
depends: []
---

## Goal
`extrude`/`pad`/`pocket` with `symmetric=true` spread the distance half on each side
(total = distance, like SolidWorks/FreeCAD "mid plane"). The spec does not say so. The
parameter also accepts the alias `both`, which in build123d (`extrude(..., both=True)`)
means the distance on each side, so total = 2 × distance. An agent that knows build123d gets
half the width without a warning. In a dry run of ModelMania 2010 I wrote
`extrude(side, 30, symmetric=true)` for a 50 mm wide hub. The part came out ±15 wide. The
first error showed up two statements later, as "the pocket splits the part" at the bore, and it did not point to the extrude.

## Acceptance criteria
- `cad spec` states for `extrude`, `pad` and `pocket`: with `symmetric=true` the distance is
  the total, half on each side (e.g. `extrude(rect(10, 10), 30, symmetric=true)` spans
  z = -15..15).
- `extrude(rect(10, 10), 30, symmetric=true)` has bbox z -15..15 and volume 3000
  (analytic). The test exists or is added.
- `extrude(rect(10, 10), 30, both=true)` is an error at `both=`. The message says that cadai
  has no `both=` and that `symmetric=true` takes the total distance (write `symmetric=true`
  with 2 × the per-side distance). The same holds for `pad` and `pocket`. `midplane=true`
  stays an alias of `symmetric`.
- No other function changes behavior. All existing checks that use `symmetric=` stay green, unchanged.

## Research
- Code: `SYMMETRIC` param in `crates/cad-lang/src/eval.rs` has names `symmetric`, `both`,
  `midplane`; only `extrude`, `pad`, `pocket` use it. `both` is also an alias of `keep` in
  `mirror` (there it means "keep both", no conflict) — that stays.
- Chosen: drop `both` from `SYMMETRIC`; in the unknown-keyword branch of the binder, when the
  builtin has `SYMMETRIC` and the keyword is `both` (any case), give a dedicated message at the
  argument. Two binder paths exist (function form and method form); both get it through one
  helper. `both=false` is an error too: the user meant build123d semantics either way.
- Rejected: keep `both` as alias with per-side meaning (2 × distance): two names with
  different totals for the same flag is a trap. Rejected: a warning: cadai has no warning
  channel in eval; an error stops before a wrong solid.
- Spec: one sentence on the extrude block with the example; mention that `both=` is not
  accepted.
- Edge: `BOTH=` (case-insensitive lookup) → same error.

## Result
- `both=` is no longer an alias of `symmetric` on `extrude`/`pad`/`pocket`. It is an error at
  the argument (any case, any value): "cadai has no `both=`; `symmetric=true` takes the total
  distance", hint "write `symmetric=true` with 2 × the per-side distance" with an example.
  `midplane=` stays an alias. `mirror(..., both=true)` (alias of `keep`) is unchanged.
- Spec: one entry under Extrude with the example `extrude(rect(10, 10), 30, symmetric=true)`
  → z = -15..15.
- Checks: 7 language + 1 CLI; 6 failed first, the symmetric/midplane volume checks lock
  existing behaviour (analytic V = 3000).
- Known limit: the CLI spec check finds `both=` anywhere in the spec (reviewer minor, kept).
