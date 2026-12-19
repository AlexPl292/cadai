# M6 hex bolt, axis Z, tip at z = 0: shank d6 z 0..20 with a 0.5 x 45 deg chamfer at the tip,
# hex head 10 across flats z 20..24 (two flats normal to Y). M6 (P = 1) external thread from
# the tip up to z = 14, ISO 68-1 basic profile; the groove ends flat at z = 14.
# Thread construction as in evals/parts/hose_adapter_m24/oracle.py.
import math

from build123d import Align, Cylinder, Helix, Plane, Polyline, Pos, RegularPolygon, Rot
from build123d import chamfer, extrude, make_face, sweep, Axis

P = 1.0
R = 3.0
L = 14.0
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
groove = Cylinder(R + P, L, align=ZMIN) - screw

bolt = Cylinder(R, 20, align=ZMIN) + Pos(0, 0, 20) * extrude(RegularPolygon(5, 6, major_radius=False), 4)
tip = bolt.edges().group_by(Axis.Z)[0]
bolt = chamfer(tip, 0.5)
result = bolt - groove
