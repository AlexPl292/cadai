---
id: T164
title: Fillet error names a narrow face, not a shallow kink, when the round cannot fit
status: ready
priority: 5
depends: [T159]
touches: [cad-lang]
---

## Goal
cadai's fillet diagnosis (`shallow_kinks` and `shallow_kink_error` in
`crates/cad-lang/src/eval.rs`) blames a convex kink with a bend in 5°–20° whenever selected
edges meet there. Its range comes from stock OCCT, where kinks of 7° and 10° failed; the
patched OCCT (patches 0002 and 0003 in `third_party/occt/7.9.3/patches/`) rounds them. In
T159's reproducer at 15° (and 12°) the fillet fails for another reason: the pocket floor face
(z = 20) is 0.641 wide, but an r = 2 round across its 75° edge needs 2.607 of it (largest
radius 0.641 · tan(37.5°) = 0.492). The error still says "the rounds on the two sides of such
a kink cannot meet ... no radius helps" and hints at `fillet2d(5)` of the kink, which does not
widen the floor. An agent following it loops. Name the real limit instead.

Reproducer (T125 arch, 15°):
```
xb = 24 - 40 * tan(15)
outer = polyline([[-xb, 0], [xb, 0], [24, 40], arc([0, 64], [-24, 40]), [-xb, 0]], plane=XZ)
body = extrude(outer, 20, symmetric=true)
pocket = extrude(rect(80, 60, center=true, plane=XZ).move(0, 0, 40) - rect(36, 80, center=true, plane=XZ).move(0, 0, 40), 12, symmetric=true) & box(80, 12, 25).move(-40, -6, 20)
p = body - pocket
rim = p.edges(created_by=pocket) & p.edges(convex=true)
result = rim.fillet(2)
```

## Acceptance criteria
- For the reproducer at 15°, the error names a face too narrow for the radius (its width
  0.641 or the edge at z = 20, x = ±18.641), not the kink as the cause, and has no hint to
  round the kink in the profile. The largest-radius note stays (R ≤ 0.4918, analytic). This
  holds on both builds (the floor limit does not depend on the OCCT patches).
- On the patched build (`CADAI_OCCT=local`), the same model with `rect(24, 80, ...)` instead
  of `rect(36, 80, ...)` at 15° gives a valid solid (no false alarm).
- On stock OCCT (Homebrew), T127's 7° checks in `crates/cad-lang/tests/rim_kink_fillet.rs`
  stay green (the kink is the cause there).
- Gate green on Homebrew's OCCT and with `CADAI_OCCT=local`.

## Research
(empty)

## Result
(empty)
