# T089 oracle. A rounded-triangle hub 20 high: three circles of radius R on a circle of
# radius 24 (centres at 90, 210, 330 degrees) joined by their outer tangent lines. It stands
# on a plate cylinder of radius P, z = 20..23. The hub foot (the hub outline at z = 20) is
# filleted with R3. At R = 18, P = 42 the hub corners touch the plate rim (24 + 18 = 42);
# the two cases here are 0.001 off that contact:
#   HUB_R=17.999 PLATE_R=42      (hub corners smaller)
#   HUB_R=18     PLATE_R=42.001  (plate larger)
# The outline is drawn from exact tangent points: the side between two corner circles is
# their common outer tangent, so each corner arc spans the outward normals theta - 60 ..
# theta + 60 about its centre at angle theta.
# Run: cd oracle && HUB_R=17.999 PLATE_R=42 uv run measure.py \
#   ../crates/cad-lang/tests/oracle/hub_corner_nudged.py
import math
import os

from build123d import (
    BuildLine,
    BuildSketch,
    Cylinder,
    GeomType,
    Line,
    Pos,
    ThreePointArc,
    extrude,
    fillet,
    make_face,
)

hub_r = float(os.environ["HUB_R"])
plate_r = float(os.environ["PLATE_R"])


def pt(theta, phi):
    """Point at normal angle phi on the corner circle centred at angle theta."""
    cx, cy = 24 * math.cos(math.radians(theta)), 24 * math.sin(math.radians(theta))
    return (cx + hub_r * math.cos(math.radians(phi)), cy + hub_r * math.sin(math.radians(phi)))


corners = [90, 210, 330]
with BuildSketch() as s:
    with BuildLine():
        for i, t in enumerate(corners):
            ThreePointArc(pt(t, t - 60), pt(t, t), pt(t, t + 60))
            nxt = corners[(i + 1) % 3]
            Line(pt(t, t + 60), pt(nxt, nxt - 60))
    make_face()
hub = extrude(s.sketch, 20)
plate = Pos(0, 0, 20 + 1.5) * Cylinder(plate_r, 3)
joined = hub + plate


def on_foot(e):
    zs = [v.Z for v in e.vertices()]
    if any(abs(z - 20) > 1e-6 for z in zs):
        return False
    # The plate's own bottom rim is not part of the hub foot.
    return not (e.geom_type == GeomType.CIRCLE and e.radius > 30)


foot = [e for e in joined.edges() if on_foot(e)]
assert len(foot) == 6, len(foot)
result = fillet(foot, 3)
