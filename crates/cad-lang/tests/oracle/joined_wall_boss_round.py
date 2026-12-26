# T274 oracle. The part of `joined_wall_boss_round.rs` before the rim round: a hub, a bar
# plate that is the hull of the hub circle and a ring segment (its sides run tangent into
# the hub wall), the thicker ring segment, a through cutout whose side lies on the ring's
# inner wall, and the concave R4 rounds where the plate meets the hub, built as in
# `boss_ring_round.py` (the solid of revolution of the corner section about the hub axis,
# intersected with the plate outline's prism).
# Run: cd oracle && T274_X0=<30|23.5> uv run measure.py \
#   ../crates/cad-lang/tests/oracle/joined_wall_boss_round.py
# T274_X0 is the x of the cutout's end near the hub; T274_PART=body measures the part
# without the hub rounds.
import math
import os

from build123d import (
    Axis,
    CenterArc,
    Circle,
    Plane,
    Pos,
    Rectangle,
    Wire,
    Face,
    extrude,
    fillet,
    make_hull,
    revolve,
)

R = 17.5  # hub radius
r = 4.0  # hub round radius
z0, t = 0.0, 8.0  # plate bottom and thickness
d = math.radians(30)
c1 = (100 * math.cos(-d), 100 * math.sin(-d))
c2 = (100 * math.cos(d), 100 * math.sin(d))
# Ring segment: R88 and R112 arcs from -30 to 30 degrees, closed by R12 half circles.
ring_wire = Wire(
    [
        CenterArc((0, 0), 88, -30, 60),
        CenterArc(c2, 12, 210, -180),
        CenterArc((0, 0), 112, 30, -60),
        CenterArc(c1, 12, -30, -180),
    ]
)
ring_face = Face(ring_wire)
outline = make_hull(Circle(R).edges() + ring_face.edges())

hub = Pos(0, 0, -8) * extrude(Circle(R), 24)
frame = extrude(outline, t)
ring = Pos(0, 0, -4) * extrude(ring_face, 16, dir=(0, 0, 1))

x0 = float(os.environ.get("T274_X0", "30"))  # the cutout's end near the hub
y = math.sqrt(88**2 - 20**2)
cut_raw = Circle(88) & Pos((x0 + 88) / 2, 0) * Rectangle(88 - x0, 40)
corners = [v for v in cut_raw.vertices() if abs(v.X - y) < 1e-6]
assert len(corners) == 2, corners
cut_p = fillet(corners, 2)
cutout = Pos(0, 0, -5) * extrude(cut_p, 20)

body = hub + frame + ring - cutout


def section(z, up):
    # The r × r square at the corner minus the disk of radius r centred at (R + r, z ± r),
    # in the XZ plane.
    zc = z + r if up else z - r
    sq = Plane.XZ * Pos(R + r / 2, (z + zc) / 2) * Rectangle(r, r)
    disk = Plane.XZ * Pos(R + r, zc) * Circle(r)
    return sq - disk


rings = revolve(section(z0, False), Axis.Z, 360) + revolve(section(z0 + t, True), Axis.Z, 360)
rings = rings & (Pos(0, 0, -10) * extrude(outline, 30))

result = body if os.environ.get("T274_PART") == "body" else body + rings
