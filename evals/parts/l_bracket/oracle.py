# L bracket: L profile on XZ (base 40 x 5, leg 5 x 30) extruded 20 symmetric about y = 0.
# Through hole r=3 in the leg along X at (y, z) = (0, 20),
# through hole r=4 in the base along Z at (x, y) = (25, 0).
from build123d import Axis, Plane, Polyline, Pos, Rot, Cylinder, extrude, make_face

outline = Polyline((0, 0), (40, 0), (40, 5), (5, 5), (5, 30), (0, 30), close=True)
bracket = extrude(Plane.XZ * make_face(outline), amount=10, both=True)
leg_hole = Pos(0, 0, 20) * Rot(0, 90, 0) * Cylinder(3, 100)
base_hole = Pos(25, 0, 0) * Cylinder(4, 100)
result = bracket - leg_hole - base_hole
# Analytic cross-check: V = 325*20 - pi*3^2*5 - pi*4^2*5 = 6500 - 125*pi.
