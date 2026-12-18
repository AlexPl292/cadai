---
id: T073
title: Profiles of several regions for pocket and extrude
status: done
priority: 4
depends: []
---

## Goal
ModelMania 2013 Phase 1 (dry run): the arm pocket is the arm outline inset by 3 minus the
boss discs. The big boss splits it into two regions, so `offset2d(outl, -3) - circle(20)`
fails with "the result splits into 2 separate regions"; the hint says to cut each piece out
of its own profile. Getting the pieces needs hand-made half-plane polygons through the boss
centre. A CAD sketch with several closed contours is normal input for a cut-extrude
(SOLIDWORKS, build123d `BuildSketch` with several faces), so agents expect it to work.

## Acceptance criteria
- Profile `-` and `&` may return a profile of several separate regions (holes allowed in
  each). Profile `+` of profiles that do not touch stays an error (the existing check).
- `pocket`, `extrude`, `pad` accept a several-region profile: the result is the same as
  using each region on its own. Checks (analytic):
  - `box(100, 20, 10).pocket((rect(90, 10, plane=plane([5, 5, 10], Z)) - rect(10, 20, plane=plane([45, 0, 10], Z))), 4)`:
    volume 20000 − 4·(90·10 − 10·10), 1 solid.
  - `extrude(rect(30, 10) - rect(10, 10, plane=plane([10, 0, 0], Z)), 5)`: 2 solids,
    volume 1000 (a value of several solids, like a pattern); `box + it` follows the
    one-solid rule.
- Operations that need one region (`fillet2d`, `offset2d`, `outline`, `loft`, `sweep`,
  `revolve`, `hull` items) give an error at the call that names the region count and says
  to split the profile, or work per region; the chosen behaviour is written in `cad spec`
  and checked.
- `cad spec` states that `-` and `&` may give several regions.

## Research
- Representation: a several-region profile is a compound of coplanar planar faces, still
  `Value::Profile(shape, plane)`. No new value type: `move`/`rotate`/`mirror` work on any
  shape already.
- Kernel: `profile_boolean` takes a face or a compound of faces on each side; `-` and `&`
  return one face or a compound of the result faces (each turned to the normal of `a`).
  `+` with more than one result region stays an error. `extrude` takes a face or a compound
  of planar faces; `BRepPrimAPI_MakePrism` on a compound gives a compound of solids.
- Pocket/pad: the prism tool is a compound of solids; the cut and `fuse_connected` already
  handle tools of several solids (patterns, `group`). Extrude returns that compound, like a
  pattern.
- One-region operations (`fillet2d`, `offset2d`, `revolve`/`revolution`/`groove`,
  `sweep*`, `loft*` sections, `hull` items): an error that names the region count, at the
  call (at the item for `loft`/`hull`). Chosen over working per region: per-region
  `fillet2d`/`offset2d` would need a merge step when grown regions touch, and loft/sweep of
  two regions has no clear meaning. Checked in the language layer with `Kernel::faces`
  (a compound profile has one face per region), so the message names the operation.
- `outline` reads one face of a part, which is always one region: nothing to do.
- Rejected: a list of profiles as the pocket argument (an agent writes `a - b` first; the
  error is what blocked the dry run); splitting by half-planes in the engine (not general).
- Edge cases: a region with a hole (cut circles out of each region); `+` of a several-region
  profile and a bridge that joins them is one region again; `box + extrude(2 regions)`
  where one region misses the box → the existing "separate solids" error.
- The T058 check `difference_that_splits_is_an_error` asserts the old rule; this task
  changes the rule, so it is replaced in a `test-fix` commit.

## Result
- Built: profile `-`/`&` return a compound of one planar face per region (each turned to
  the normal of the left profile). Kernel `profile_boolean` and `extrude` take a face or a
  compound of planar faces. `pocket`/`pad` use the existing several-solid tool paths;
  `extrude` returns one solid per region.
- One-region operations (`fillet2d`, `offset2d`, `revolve`/`revolution`/`groove`, `sweep*`,
  `loft*` sections, `hull` items) give an error with the region count and a "split" hint,
  at the call or at the item.
- A union of a split profile that does not join all regions names the split input instead
  of "do not touch".
- Checks: 18 language + 1 CLI, all analytic; 17 failed first, the `+` guard passes by
  design. The T058 split check was replaced (test-fix 338bc47).
- Limits: no per-region `fillet2d`/`offset2d`; `+` and `mirror(keep=true)` of a split
  profile must join all regions.
