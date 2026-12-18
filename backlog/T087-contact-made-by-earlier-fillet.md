---
id: T087
title: Tangent contact made by an earlier fillet gets a fitting hint
status: ready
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

## Result
