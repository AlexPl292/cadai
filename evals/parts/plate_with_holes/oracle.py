# 40 x 20 x 5 plate, corner at the origin, two through holes r=3 at (10,10) and (30,10).
from build123d import Align, Box, Cylinder, Pos

plate = Box(40, 20, 5, align=Align.MIN)
hole = Cylinder(3, 5, align=(Align.CENTER, Align.CENTER, Align.MIN))
result = plate - Pos(10, 10, 0) * hole - Pos(30, 10, 0) * hole
