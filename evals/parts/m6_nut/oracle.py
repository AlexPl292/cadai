# M6 hex nut, axis Z: 10 across flats (two flats normal to Y), z 0..5, M6 (P = 1) internal
# thread through it, ISO 68-1 basic profile (the space of the basic external thread: minor
# d1 = 6 - 5H/4 hole, groove up to d6). Thread construction as in
# evals/parts/hose_adapter_m24/oracle.py; the thread space is the trimmed screw cut to z 0..5.
import math

from build123d import Align, Cylinder, Helix, Plane, Polyline, Pos, RegularPolygon, Rot
from build123d import extrude, make_face, sweep

P = 1.0
R = 3.0
L = 5.0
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

turns = (L + 2 * P) / P
seam = math.degrees(math.pi + math.pi * math.modf(turns)[0])


def cylinder(r, z0, z1):
    return Pos(0, 0, z0) * Rot(0, 0, seam) * Cylinder(r, z1 - z0, align=ZMIN)


screw = cylinder(r1, -2 * P, L + 2 * P) + tooth
screw = screw & cylinder(R, -3 * P, L + 3 * P)
space = screw & Cylinder(R + P, L, align=ZMIN)

nut = extrude(RegularPolygon(5, 6, major_radius=False), L)
result = nut - space
