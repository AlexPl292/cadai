# T263 oracle. The T253 boss-ring round (the R corner section revolved about the boss axis,
# clipped to the plate outline) on the ModelMania 2008 arm profiles of T263, with the plate
# sides exactly tangent to the hub: hub R17.5 × 30, plate 14 thick at z 3, R4 rounds at the
# plate top (z 17, ring up to z 21) and bottom (z 3, ring down to z -1, cut flush at the hub
# bottom z 0).
# Run: cd oracle && T263_CASE=<b|c> uv run measure.py \
#   ../crates/cad-lang/tests/oracle/boss_ring_near_tangent.py
# T263_PART=rings measures the rings alone.
# b: straight arm, outline rect x 0..100, y ±17.5 + circle(17.5).
# c: the session's arm, the R175 side arc ending at its exact tangent point on the hub.
import math
import os

from build123d import (
    Axis,
    Box,
    Circle,
    Cylinder,
    Line,
    Plane,
    Polyline,
    Pos,
    Rectangle,
    ThreePointArc,
    Wire,
    extrude,
    make_face,
    revolve,
)

R = 17.5  # boss radius
r = 4.0  # round radius
case = os.environ.get("T263_CASE", "b")

if case == "b":
    arm = make_face(Polyline((0, -17.5), (100, -17.5), (100, 17.5), (0, 17.5), close=True))
else:
    # Tangent point and R175 centre: the side circle touches the hub circle from outside,
    # so the centre is at 175 + 17.5 from the axis along the tangent point's direction.
    t = (-2.601595128811695, 17.305539656010247)
    k = (175 + R) / R
    c = (t[0] * k, t[1] * k)
    a = (81.65959, 54.47881)
    # The arc's midpoint: the centre plus 175 along the mean direction of its ends.
    ua = ((a[0] - c[0]) / 175, (a[1] - c[1]) / 175)
    ut = ((t[0] - c[0]) / 175, (t[1] - c[1]) / 175)
    m = (ua[0] + ut[0], ua[1] + ut[1])
    n = math.hypot(*m)
    mid = (c[0] + 175 * m[0] / n, c[1] + 175 * m[1] / n)
    pts = [(0, -17.5), (99.84864, -17.5), (99.84864, -5.5), (89.22145, 45.16118), a]
    edges = Polyline(*pts).edges() + [ThreePointArc(a, mid, t), Line(t, pts[0])]
    arm = make_face(Wire(edges))
outline = arm + Circle(R)
bars = Pos(0, 0, 3) * extrude(outline, 14)
hub = Pos(0, 0, 15) * Cylinder(R, 30)
body = hub + bars


def section(z, up):
    # The r × r square at the corner minus the disk of radius r centred at (R + r, z ± r),
    # in the XZ plane.
    zc = z + r if up else z - r
    sq = Plane.XZ * Pos(R + r / 2, (z + zc) / 2) * Rectangle(r, r)
    disk = Plane.XZ * Pos(R + r, zc) * Circle(r)
    return sq - disk


rings = revolve(section(17, True), Axis.Z, 360) + revolve(section(3, False), Axis.Z, 360)
rings = rings & (Pos(0, 0, -10) * extrude(outline, 60))
rings = rings & (Pos(0, 0, 15) * Box(400, 400, 30))

result = rings if os.environ.get("T263_PART") == "rings" else body + rings
