# Box 60 x 40 x 25 with its 4 vertical edges filleted r=5, shelled inward 2 thick, top open.
from build123d import Align, Axis, Box, offset

box = Box(60, 40, 25, align=Align.MIN)
rounded = box.solid().fillet(5, box.edges().filter_by(Axis.Z))
top = rounded.faces().sort_by(Axis.Z)[-1]
result = offset(rounded, amount=-2, openings=top)
# Analytic cross-check: outer 25*(2400 - 4*(25 - 25*pi/4)) = 57500 + 625*pi; the cavity is the
# rounded rectangle 56 x 36 with r 3 (area 1980 + 9*pi) from z 2 to 25:
# V = 57500 + 625*pi - 23*(1980 + 9*pi) = 11960 + 418*pi.
