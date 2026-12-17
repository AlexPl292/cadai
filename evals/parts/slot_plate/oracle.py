# Plate 60 x 30 x 8 centered on the origin in XY, a boss r=8 h=10 on top at the centre,
# a slot pocket 4 deep in the top face: straight part x 15..25, width 8, round ends r=4.
from build123d import Align, Box, Cylinder, Pos, SlotCenterToCenter, extrude

plate = Box(60, 30, 8, align=(Align.CENTER, Align.CENTER, Align.MIN))
boss = Pos(0, 0, 8) * Cylinder(8, 10, align=(Align.CENTER, Align.CENTER, Align.MIN))
slot = extrude(Pos(20, 0, 4) * SlotCenterToCenter(10, 8), amount=4)
result = plate + boss - slot
# Analytic cross-check: V = 14400 + 640*pi - 4*(80 + 16*pi) = 14080 + 576*pi.
