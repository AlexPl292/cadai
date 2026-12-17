# Box 40 x 30 x 20 with its four side faces drafted 5 degrees about its bottom face (XY):
# the part gets smaller going up.
from build123d import Align, Axis, Box, Plane, draft

blank = Box(40, 30, 20, align=Align.MIN)
sides = blank.faces().filter_by(Axis.Z, reverse=True)
result = draft(sides, Plane.XY, 5)
# Analytic cross-check: t = tan 5 deg, A(z) = (40 - 2zt)(30 - 2zt) is quadratic in z, so the
# prismatoid formula is exact: V = 20/6 * (A(0) + 4A(10) + A(20)) = 21631.962927893...;
# top face 40 - 40t = 36.50045 by 30 - 40t = 26.50045.
