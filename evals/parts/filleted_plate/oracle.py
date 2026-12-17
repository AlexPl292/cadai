# Plate 40 x 30 x 8 with its 4 vertical edges filleted r=5,
# then a through bore r=4 at the plate centre (20, 15).
from build123d import Align, Axis, Box, Cylinder, Pos

plate = Box(40, 30, 8, align=Align.MIN)
rounded = plate.solid().fillet(5, plate.edges().filter_by(Axis.Z))
bore = Pos(20, 15, 0) * Cylinder(4, 8, align=(Align.CENTER, Align.CENTER, Align.MIN))
result = rounded - bore
# Analytic cross-check: V = 8*(1200 - 4*(25 - 25*pi/4)) - pi*4^2*8 = 8800 + 72*pi.
