# M24x2 hose adapter (ModelRift T3 shape, our dimensions), axis Z.
# Thread z 0..12: core cylinder at the ISO basic minor radius r1 = 12 - 5H/8 (H = sqrt(3)/2 * P)
# plus one right-hand helical ridge with the ISO basic profile (60 deg flanks, crest flat P/8
# at r 12, ridge width 3P/4 at r1); the ridge ends flat in the planes z = 0 and z = 12.
# Hex flange z 12..20, 30 across flats, two flats normal to Y. Shank d11 z 20..45; three barbs,
# each a cone from d14 (flange side) to d11 over 6 mm, starting at z 27, 33, 39.
# Through channel d8. No chamfers, no fillets.
import math

from build123d import Align, Cone, Cylinder, Helix, Plane, Polyline, Pos, RegularPolygon
from build123d import extrude, make_face, sweep

P = 2.0
R = 12.0
r1 = R - 5 * math.sqrt(3) / 16 * P
k = math.tan(math.radians(30))
ri = r1 - 0.2  # the ridge reaches 0.2 into the core: no coincident cylinder faces in the union


def half_width(r):
    return 3 * P / 8 - k * (r - r1)


ZMIN = (Align.CENTER, Align.CENTER, Align.MIN)
corners = [(ri, -half_width(ri)), (R, -half_width(R)), (R, half_width(R)), (ri, half_width(ri))]
# Axial XZ section with its normal along +Y, the helix tangent direction at its start.
section = make_face(Plane(origin=(0, 0, 0), x_dir=(1, 0, 0), z_dir=(0, 1, 0)) * Polyline(*corners, close=True))
ridge = Pos(0, 0, -3) * sweep(section, path=Helix(pitch=P, height=18, radius=R), is_frenet=True)
assert ridge.is_valid and ridge.volume > 0
# Fusing the trimmed ridge with a core of the same length drops the ridge (OCCT returns the core
# alone, still valid: the blog's lost-core failure in reverse). Fusing first and trimming the
# long screw keeps it.
screw = Pos(0, 0, -3) * Cylinder(r1, 18, align=ZMIN) + ridge
body = screw & Cylinder(13, 12, align=ZMIN)
body = body +Pos(0, 0, 12) * extrude(RegularPolygon(15, 6, major_radius=False), 8)
body = body + Pos(0, 0, 20) * Cylinder(5.5, 25, align=ZMIN)
for z in (27, 33, 39):
    body = body + Pos(0, 0, z) * Cone(7, 5.5, 6, align=ZMIN)
body = body - Cylinder(4, 200)
result = body

# Analytic cross-check (the T155 test repeats it):
# A screw-invariant ridge has the same section area at every z, so its volume in a slab of
# length L is L/P * 2*pi * integral(r1..R) r*w(r) dr, w(r) = 3P/4 - 2*tan30*(r - r1).
# thread core   pi*r1^2*12
# thread ridge  12/P * 2*pi * [(3P/8 + k*r1)*r^2 - 2k*r^3/3] from r1 to R
# hex           sqrt(3)/2 * 30^2 * 8
# shank         pi*5.5^2*25
# barbs         3 * (pi*6/3*(7^2 + 7*5.5 + 5.5^2) - pi*5.5^2*6) = 162*pi
# channel       -pi*4^2*45
