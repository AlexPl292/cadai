# Bracket made of a half and its mirror image about YZ. Half: base 30 x 20 x 5 from x = 0
# to 30, an upright 5 x 20 x 20 on its outer end (x 25..30, z 5..25), a through hole r=3
# in the base at (15, 10).
from build123d import Align, Box, Cylinder, Plane, Pos, mirror

MIN = Align.MIN
base = Box(30, 20, 5, align=MIN)
upright = Pos(25, 0, 5) * Box(5, 20, 20, align=MIN)
hole = Pos(15, 10, 0) * Cylinder(3, 5, align=(Align.CENTER, Align.CENTER, MIN))
half = base + upright - hole
result = half + mirror(half, Plane.YZ)
# Analytic cross-check: V = 2*(30*20*5 + 5*20*20 - pi*3^2*5) = 10000 - 90*pi.
