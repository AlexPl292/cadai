# Snap-fit enclosure, lid part (bench task snapfit_box), in assembled position on the box of
# evals/parts/snapfit_box/oracle.py.
# Plate 54.8 x 30.8 x 2 at z 25..27. Lip under the plate: rectangular ring z 21..25, outer
# 50.4 x 26.4 (0.2 clearance to the 50.8 x 26.8 cavity), wall 1.2 -> inner 48 x 24.
# Snap beads on the outer face of both long lip sides, x -5..5: a wedge with the YZ section
# (13.2, 21), (13.7, 22), (13.2, 22) (mirrored for -y); each sits in the box groove with 0.2
# clearance on every side.
# Five vent slots 2 x 20 through the plate, centres x = -12, -6, 0, 6, 12, y = 0.
from build123d import Align, Box, Plane, Polyline, Pos, extrude, make_face

MIN = (Align.CENTER, Align.CENTER, Align.MIN)

body = Pos(0, 0, 25) * Box(54.8, 30.8, 2, align=MIN)
body = body + Pos(0, 0, 21) * (Box(50.4, 26.4, 4, align=MIN) - Box(48, 24, 10, align=MIN))
for s in (-1, 1):
    section = make_face(Polyline((13.2 * s, 21), (13.7 * s, 22), (13.2 * s, 22), close=True))
    # Plane.YZ: local (x, y) = global (y, z), normal +X; centred extrusion spans x -5..5.
    body = body + extrude(Plane.YZ * section, amount=5, both=True)
for x in (-12, -6, 0, 6, 12):
    body = body - Pos(x, 0, 24) * Box(2, 20, 4, align=MIN)

result = body.clean()
# Analytic cross-check:
# plate 54.8*30.8*2 = 3375.68; lip (50.4*26.4 - 48*24)*4 = 714.24
# beads 2 * (0.5*1/2) * 10 = 5; slots 5*2*20*2 = 400
# V = 3375.68 + 714.24 + 5 - 400 = 3694.92
