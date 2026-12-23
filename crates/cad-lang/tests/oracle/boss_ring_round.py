# T253 oracle. A concave R round where a plate meets a boss and the plate sides run tangent
# into the boss: the solid of revolution of the R corner section about the boss axis,
# intersected with the plate's outline extruded along the axis, added to the part.
# Run: cd oracle && T253_CASE=<a|top|y2008> uv run measure.py \
#   ../crates/cad-lang/tests/oracle/boss_ring_round.py
# T253_PART=rings measures the rings alone.
import os

from build123d import (
    Axis,
    Box,
    Circle,
    Cylinder,
    Plane,
    Pos,
    Rectangle,
    extrude,
    make_hull,
    revolve,
    Sketch,
)

R = 17.5  # boss radius
r = 4.0  # round radius
case = os.environ.get("T253_CASE", "a")
if case == "y2008":
    z0, t, hub_h = 13.0, 14.0, 30.0
else:
    z0, t, hub_h = 10.0, 10.0, 40.0
levels = {"a": [z0, z0 + t], "top": [z0 + t], "y2008": [z0, z0 + t]}[case]

outline = make_hull((Circle(R) + Pos(100, 0) * Circle(12)).edges())
plate = Pos(0, 0, z0) * extrude(outline, t)
hub = Pos(0, 0, hub_h / 2) * Cylinder(R, hub_h)
body = hub + plate


def section(z, up):
    # The r × r square at the corner minus the disk of radius r centred at (R + r, z ± r),
    # in the XZ plane.
    zc = z + r if up else z - r
    sq = Plane.XZ * Pos(R + r / 2, (z + zc) / 2) * Rectangle(r, r)
    disk = Plane.XZ * Pos(R + r, zc) * Circle(r)
    return sq - disk


rings = None
for z in levels:
    up = z == z0 + t
    ring = revolve(section(z, up), Axis.Z, 360)
    rings = ring if rings is None else rings + ring
prism = Pos(0, 0, -10) * extrude(outline, 60)
rings = rings & prism
if case == "y2008":
    rings = rings & Pos(0, 0, hub_h / 2) * Box(200, 200, hub_h)

result = rings if os.environ.get("T253_PART") == "rings" else body + rings
