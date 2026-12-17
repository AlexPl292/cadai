# Flange r=12 h=4 on z=0, coaxial hub r=6 from z=4 to z=20, through bore r=3.
from build123d import Align, Cylinder, Pos

base = (Align.CENTER, Align.CENTER, Align.MIN)
flange = Cylinder(12, 4, align=base)
hub = Pos(0, 0, 4) * Cylinder(6, 16, align=base)
bore = Cylinder(3, 20, align=base)
result = flange + hub - bore
