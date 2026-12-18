---
id: T087
title: Tangent contact made by an earlier fillet gets a fitting hint
status: done
priority: 4
depends: []
---

## Goal
When a fillet runs into a tangent contact that an earlier fillet made (the end of a hub
junction round touches a slot arch), cadai says to move "the boss" by 0.001. There is no
boss to move: the contact is on a face that the earlier fillet statement made. The agent
gets no usable way out. Found in a dry run of ModelMania 2018 Phase 1 (yoke): after the
concave hub loop is filleted first (as the T086 message says), the R2 fillet of the slot
rims and arm outlines fails at 4 + 12 contacts. The other order (rims first) fails at
contacts too, and that eval took 227 s.

## Acceptance criteria
Reproducer (yoke, tapered arms; the last statement fails):
```
h = 67
c = 40
ro = 24
ri = 11
a = 7
b = 2
xb = ro - c * tan(a)
outer = polyline([[-xb, 0], [xb, 0], [ro, c], arc([0, c + ro], [-ro, c]), [-xb, 0]], plane=XZ)
slot = rect(2 * ri, c + 1, center=true, plane=XZ).move(0, 0, (c - 1) / 2) + circle(ri, at=[0, c], plane=XZ)
yt = 10 * cos(b)
zt = 10 - 10 * sin(b)
ytop = yt + (70 - zt) * tan(b)
side = extrude(polyline([[-yt, zt], arc([0, 0], [yt, zt]), [ytop, 70], [-ytop, 70], [-yt, zt]], plane=YZ), 60, symmetric=true)
arms = extrude(outer, 40, symmetric=true) & side
hub = arms + cylinder(13, h - c).move(0, 0, c)
cut = hub - extrude(slot, 40, symmetric=true)
cc = (cut.edges(created_by=hub) - cut.edges(">Z") - cut.edges("|Z") - cut.edges(created_by=cut)).fillet(2)
rest = cc.edges() - cc.edges(created_by=cc) - cc.edges(">Z") - (cc.edges(created_by=cut) & cc.edges(created_by=hub))
result = rest.fillet(2)
```
- The error at `fillet` of `result` names the statement `cc` as the maker of a face at the
  contact, and the hint does not contain "on the boss".
- The hint gives a way that works: Research must find one (another fillet order, a
  different selection split, or a construction) and verify it in build123d; a check then
  evaluates it to a valid solid with the build123d volume (± 1e-6 relative). If Research
  finds no working way, the hint says so and names the edges that fail; the task Result
  records that.
- Existing tangent-contact checks (T074) stay green.

## Research
- Split of the failing `rest`: the slot rims (`created_by=cut`) work after `cc`. The arm
  outlines (14 edges: R24 top rims, tapered sides, end lines) fail. Their tangent chains
  end where the `cc` fillet faces end on the R24 top and the side planes; the kernel
  reports those vertices as tangent contacts.
- Way that works (cadai and build123d): round the arm outlines on `cut` first, then the
  concave hub junction (`cc`), then the slot rims. build123d (oracle/measure.py, GK):
  35177.256746522144, 58 faces, 127 edges; cadai the same counts and volume to 1e-6.
  Also works: outlines on `arms` before the hub is fused (another construction; not the
  hint, as it moves a boolean).
- Rejected: the "rims first" order (fails, 227 s in the T086 dry run); one statement for
  all (fails, T086); moving a feature by 0.001 (no boss; the contact is the end of a
  fillet face).
- Approach: the evaluator records each successful fillet/chamfer statement and the name
  of the part it changed. When a contact on the selected chains is an end of an edge
  tagged by such a statement, the error names that statement, lists the selected edges
  whose chains run into it, and the hint says: round those edges on the changed part
  (`cut`) before `cc`, then `cc`, then the other edges. No probe of the order (it needs
  a rebuild of the earlier statements).
- Found while implementing: the slot rims also run into `cc` contacts (on the arch) but
  work. Moving only the 4 failing R24 rims before `cc` fails too: the outline edges that
  meet them at a corner then end on the new round. So the named set is: edges whose
  chains reach a `cc` contact and fail alone, grown by selected edges sharing a corner.
- Edge cases: a contact with no earlier round keeps the T074 message; a round input that
  has no name gets "the part that `cc` changes".

## Result
- Built: `Ev` records each fillet/chamfer statement (with the name of its input) whose
  tag is new on the part. A T074 tangent contact at an edge of such a round names it; the
  message lists the edges to move (fail alone + corner neighbours, with tags) and the
  hint orders them before the round on its input. A round inside the failing statement
  gets a "split the statement" hint.
- Reproducer: names `cc` and 14 arm-outline edges (exactly the set that works first);
  slot rims stay after `cc`. Following it: valid, 58 faces, volume = build123d GK
  35177.256746522144 within 1e-6.
- Checks: 4a741c5 (2; 1 red first, the follow-the-hint one passes by design), review
  checks 9a296f1 (2, both red first).
- Limits: the order is not probed (it needs a rebuild of earlier statements); a round
  whose statement also made a primitive is not recorded (its tag is ambiguous), so such
  contacts keep the T074 hint; one probe fillet per edge that reaches a contact (≤ 200).
