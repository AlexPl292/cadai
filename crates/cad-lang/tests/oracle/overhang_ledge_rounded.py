# T088 oracle. Clevis body: the hull of circle R20 at (x 0, z 0) and circle R14 at
# (x 0, z 44) on the XZ plane. `lower` = its x >= 0 half below z = 26, turned about Z.
# `tang` = the hull part above z = 26, 12 thick (y -6..6). The tang outline on both tang
# faces (the two side lines and the R14 arc, above z = 27) is rounded R2 on the tang alone,
# then the tang joins the turned body.
# Run: cd oracle && uv run measure.py ../crates/cad-lang/tests/oracle/overhang_ledge_rounded.py
#
# The outline is drawn from the exact tangent points (sin t = (20 - 14) / 44): build123d
# make_hull puts them about 0.03 off, which changes the volume by 7e-6.
import math

from build123d import (
    Axis,
    BuildLine,
    BuildSketch,
    Line,
    Plane,
    Pos,
    Rectangle,
    ThreePointArc,
    extrude,
    fillet,
    make_face,
    revolve,
)

t = math.asin(6 / 44)
c, s_ = math.cos(t), math.sin(t)
with BuildSketch(Plane.XZ) as s:
    with BuildLine():
        Line((20 * c, 20 * s_), (14 * c, 44 + 14 * s_))
        ThreePointArc((14 * c, 44 + 14 * s_), (0, 58), (-14 * c, 44 + 14 * s_))
        Line((-14 * c, 44 + 14 * s_), (-20 * c, 20 * s_))
        ThreePointArc((-20 * c, 20 * s_), (0, -20), (20 * c, 20 * s_))
    make_face()
outline = s.sketch
half = outline & (Plane.XZ * Pos(15, 3) * Rectangle(30, 46))
lower = revolve(half.faces()[0], Axis.Z)
upper = outline & (Plane.XZ * Pos(0, 46) * Rectangle(60, 40))
tang0 = extrude(upper, 6, both=True)


def outline_edge(e):
    c = e.center()
    return c.Z > 27 and abs(abs(c.Y) - 6) < 1e-6 and abs(e.tangent_at(0.5).Y) < 1e-9


edges = [e for e in tang0.edges() if outline_edge(e)]
assert len(edges) == 6, [(e.center(), e.length) for e in edges]
tang = fillet(edges, 2)
result = lower + tang
