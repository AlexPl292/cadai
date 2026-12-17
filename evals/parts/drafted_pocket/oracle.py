# Block 60 x 40 x 20, a pocket 30 x 20 x 10 deep in the top face, its four walls drafted
# 5 degrees about the pocket floor (z = 10): the pocket gets wider toward its open face.
from build123d import Align, Axis, Box, Plane, Pos, draft

block = Box(60, 40, 20, align=Align.MIN)
cut = block - Pos(15, 10, 10) * Box(30, 20, 10, align=Align.MIN)
# Pocket walls: vertical faces with their centre above z = 10 (outer walls are centred at 10).
walls = [f for f in cut.faces().filter_by(Axis.Z, reverse=True) if f.center().Z > 12]
assert len(walls) == 4
result = draft(walls, Plane.XY.offset(10), 5)
# Analytic cross-check: t = tan 5 deg, the pocket section s above its floor is
# P(s) = (30 + 2st)(20 + 2st), quadratic, so V = 48000 - 10/6 * (P(0) + 4P(5) + P(10))
# = 41552.350994042...
