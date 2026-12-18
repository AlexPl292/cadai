# T074 oracle. Figure-eight body 30 high: circles r20 at x = +-30 joined by concave R40 arcs
# (centres (0, +-sqrt(60^2 - 30^2)), tangent to both circles). A tube r13 along Y, y -20..20,
# axis at z = 16.999 (0.001 below the tangency with the top face). The two curves where the
# tube meets the R40 walls are filleted with R3.
# Run: cd oracle && uv run measure.py ../crates/cad-lang/tests/oracle/tangent_tube_nudged.py
import math

from build123d import (
    Axis,
    BuildLine,
    BuildSketch,
    Cylinder,
    GeomType,
    Pos,
    Rot,
    ThreePointArc,
    extrude,
    fillet,
    make_face,
)

c = 30
yc = math.sqrt(60 * 60 - c * c)
tx, ty = c * 40 / 60, yc * 20 / 60
with BuildSketch() as s:
    with BuildLine():
        ThreePointArc((tx, ty), (c + 20, 0), (tx, -ty))
        ThreePointArc((tx, -ty), (0, -(yc - 40)), (-tx, -ty))
        ThreePointArc((-tx, -ty), (-c - 20, 0), (-tx, ty))
        ThreePointArc((-tx, ty), (0, yc - 40), (tx, ty))
    make_face()
body = extrude(s.sketch, 30)
tube = Pos(0, 0, 16.999) * Rot(90, 0, 0) * Cylinder(13, 40)
joined = body + tube
# The tube/wall curves are the only edges that are neither lines nor circles.
curves = [e for e in joined.edges() if e.geom_type not in (GeomType.LINE, GeomType.CIRCLE)]
assert len(curves) == 2, len(curves)
result = fillet(curves, 3)
