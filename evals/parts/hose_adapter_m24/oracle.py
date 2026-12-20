# M24x2 hose adapter (ModelRift T3 shape, our dimensions), axis Z.
# Thread z 0..12: ISO 68-1 basic profile, P = 2, H = sqrt(3)/2 * P: major radius R = 12, minor
# radius r1 = R - 5H/8 (root flat P/4), crest flat P/8 at R, 60 deg flanks; one right-hand
# helical tooth, cut off flat in the planes z = 0 and z = 12.
# Hex flange z 12..20, 30 across flats, two flats normal to Y. Shank d11 z 20..45; three barbs,
# each a cone from d14 (flange side) to d11 over 6 mm, starting at z 27, 33, 39.
# Through channel d8. No chamfers, no fillets.
#
# Thread construction: OCCT drops the tooth silently when a cylinder whose end circles cross
# the helical flanks trims it (the blog's lost-core failure in another form). So the tooth
# (reaching P/8 into the core and P/16 past R, one pitch longer than the thread at each end)
# is fused with a longer core, trimmed to R by a cylinder that ends past it, and the groove
# (a d28 band z 0..12 minus that screw) is cut from the turned body. The cylinders' seams are
# turned away from the planes of the tooth's end faces. The crest is the body's own d24
# cylinder.
import math

from build123d import Align, Cone, Cylinder, Helix, Plane, Polyline, Pos, RegularPolygon, Rot
from build123d import extrude, make_face, sweep

P = 2.0
R = 12.0
L = 12.0
H = math.sqrt(3) / 2 * P
r1 = R - 5 * H / 8
k = math.tan(math.radians(30))


def half_width(r):
    return 3 * P / 8 - k * (r - r1)


ZMIN = (Align.CENTER, Align.CENTER, Align.MIN)
ri, ro = r1 - P / 8, R + P / 16
corners = [(ri, -half_width(ri)), (ro, -half_width(ro)), (ro, half_width(ro)), (ri, half_width(ri))]
section = make_face(Plane.XZ * Polyline(*corners, close=True))
tooth = Pos(0, 0, -P) * sweep(section, path=Helix(pitch=P, height=L + 2 * P, radius=R), is_frenet=True)
assert tooth.is_valid and tooth.volume > 0

turns = (L + 2 * P) / P
seam = math.degrees(math.pi + math.pi * math.modf(turns)[0])


def cylinder(r, z0, z1):
    return Pos(0, 0, z0) * Rot(0, 0, seam) * Cylinder(r, z1 - z0, align=ZMIN)


untrimmed = cylinder(r1, -2 * P, L + 2 * P) + tooth
screw = untrimmed & cylinder(R, -3 * P, L + 3 * P)


def adapter(start=0.0, trim=True):
    """The adapter with the thread turned by `start` degrees about Z against the d24 body
    cylinder (the prompt leaves the thread's start angle free; `start_angles.py` measures the
    face types over it). `trim=False` cuts the groove with the screw not trimmed to R: the
    same part, since the body cylinder trims the tooth. OCCT builds the trimmed screw from
    about 345 to 180 degrees and the untrimmed one from about 90 to 330 degrees; outside its
    range each gives an invalid solid or drops the tooth."""
    turned = screw if trim else untrimmed
    turned = Rot(0, 0, start) * turned if start else turned
    groove = Cylinder(R + P, L, align=ZMIN) - turned
    body = Cylinder(R, L, align=ZMIN)
    body = body + Pos(0, 0, 12) * extrude(RegularPolygon(15, 6, major_radius=False), 8)
    body = body + Pos(0, 0, 20) * Cylinder(5.5, 25, align=ZMIN)
    for z in (27, 33, 39):
        body = body + Pos(0, 0, z) * Cone(7, 5.5, 6, align=ZMIN)
    body = body - Pos(0, 0, -5) * Cylinder(4, 60, align=ZMIN)
    return body - groove


result = adapter()

# Analytic cross-check (evals/tests/hose_reference.rs repeats it):
# A screw-invariant tooth has the same section area at every z, so its volume in a slab of
# length L is L/P * 2*pi * integral(r1..R) r*w(r) dr, w(r) = 3P/4 - 2*tan30*(r - r1).
# thread core   pi*r1^2*12
# thread tooth  12/P * 2*pi * [(3P/8 + k*r1)*r^2 - 2k*r^3/3] from r1 to R
# hex           sqrt(3)/2 * 30^2 * 8
# shank         pi*5.5^2*25
# barbs         3 * (pi*6/3*(7^2 + 7*5.5 + 5.5^2) - pi*5.5^2*6) = 162*pi
# channel       -pi*4^2*45
