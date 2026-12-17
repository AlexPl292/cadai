# Plate 40 × 40 × 5 with a square-to-round transition on top: square 30 at z 5 lofted to a
# circle r 8 at z 35, both centred at (20, 20); then a bore r 4 through the whole part.
from build123d import Align, Box, Circle, Cylinder, Plane, Pos, Rectangle, loft

plate = Box(40, 40, 5, align=(Align.MIN, Align.MIN, Align.MIN))
base = Plane.XY.offset(5) * Pos(20, 20) * Rectangle(30, 30)
neck = Plane.XY.offset(35) * Pos(20, 20) * Circle(8)
bore = Pos(20, 20, 0) * Cylinder(4, 35, align=(Align.CENTER, Align.CENTER, Align.MIN))
result = plate + loft([base, neck]) - bore
