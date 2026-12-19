# Shelf bracket (ModelRift T1 shape, our dimensions): shelf plate 60 x 40 x 4 on XY, wall plate
# 4 x 40 x 60 on YZ. Inside corner edge (x=4, z=4) R4; two 4 mm gussets flush with the sides,
# triangle (4,4) (34,4) (4,34) in XZ; free plate corners R3; two countersunk holes in the wall
# plate along X at (y, z) = (12, 45), (28, 45): d4.5 through, 90 deg countersink to d9 at x=4;
# two plain d4 holes in the shelf plate along Z at (x, y) = (45, 12), (45, 28).
from build123d import Axis, Box, Cone, Cylinder, Plane, Polyline, Pos, Rot, extrude, make_face
from build123d import Align

shelf = Box(60, 40, 4, align=Align.MIN)
wall = Box(4, 40, 60, align=Align.MIN)
body = (shelf + wall).clean()

inner = body.edges().filter_by(Axis.Y).filter_by_position(Axis.X, 3.9, 4.1).filter_by_position(
    Axis.Z, 3.9, 4.1
)
body = body.fillet(4, inner)

free = [
    e
    for e in body.edges()
    if (e.center().X > 59.9 and abs(e.center().Z - 2) < 1e-6)
    or (e.center().Z > 59.9 and abs(e.center().X - 2) < 1e-6)
]
assert len(free) == 4, len(free)
body = body.fillet(3, free)

triangle = make_face(Polyline((4, 4), (34, 4), (4, 34), close=True))
# Plane.XZ normal is -Y: extrude by -4 puts the slab at y in [0, 4].
gusset = extrude(Plane.XZ * triangle, amount=-4)
body = body + gusset + Pos(0, 36, 0) * gusset

for y in (12, 28):
    body = body - Pos(45, y, 0) * Cylinder(2, 100)
    # Along X: cylinder axis Z rotated onto X.
    body = body - Pos(0, y, 45) * Rot(0, 90, 0) * Cylinder(2.25, 100)
    # 90 deg countersink: cone from r 0 at x=-0.5 (apex inside the hole) to r 4.5 at x=4.
    # Same rotation as the hole cylinder, so their seams line up and the junction circle stays
    # one edge (a mismatched seam splits it into two arcs: same solid, 2 more edges).
    sink = Pos(-0.5, y, 45) * Rot(0, 90, 0) * Cone(0, 4.5, 4.5, align=(Align.CENTER, Align.CENTER, Align.MIN))
    body = body - sink

result = body
# Analytic cross-check:
# plates 60*40*4 + 4*40*56 = 18560
# inside R4 fillet between the gussets: (16 - 4*pi) * 32
# gussets 2 * 4 * 450 = 3600 (each gusset contains the fillet inside its slab)
# free corners 4 * 4 * (9 - 9*pi/4) removed
# shelf holes 2 * pi * 2^2 * 4 = 32*pi removed
# wall holes 2 * (pi * 2.25^2 * 4 + extra countersink 15.1875*pi) = 2 * 35.4375*pi removed
#   (frustum r 4.5 -> 2.25 over 2.25 mm: pi*2.25/3*(20.25+10.125+5.0625) = 26.578125*pi,
#    minus the hole cylinder inside it pi*5.0625*2.25 = 11.390625*pi)
# V = 18560 + 512 - 128*pi + 3600 - 144 + 36*pi - 32*pi - 70.875*pi = 22528 - 194.875*pi
