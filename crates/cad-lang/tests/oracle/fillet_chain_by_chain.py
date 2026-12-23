# T245 oracle: a hub along X and a web with one R50 top corner; the two concave lines where
# the web sides meet the hub (y = ±10) filleted R50 one after the other. Body, built here as
# in the cadai model:
#   hub = cylinder(40, 80).rotate(90, axis=Y)
#   web = extrude(polyline([[0, 0], [80, 0], [80, 100], [50, 100], radius_arc([0, 50], 50),
#                 [0, 0]], plane=XZ), 20, symmetric=true)
#   body = hub + web
# (the radius_arc from (50, 100) to (0, 50) rounds the top-left corner: centre (50, 50).)
# One `fillet(both edges, 50)` fails in build123d. Stage 1: R50 on the +y edge. Stage 2: R50
# on the edge of stage 1 that lies on the -y edge.
# SQUARE=1 builds the web with a square top (no R50 corner) and fillets both edges in one call.
# Run: cd oracle && uv run measure.py ../crates/cad-lang/tests/oracle/fillet_chain_by_chain.py
import math
import os

from build123d import (
    Axis,
    GeomType,
    Plane,
    Polyline,
    RadiusArc,
    Cylinder,
    Align,
    Rotation,
    Wire,
    Face,
    extrude,
    fillet,
)

R = 50.0
square = os.environ.get("SQUARE") == "1"

hub = Rotation(0, 90, 0) * Cylinder(40, 80, align=(Align.CENTER, Align.CENTER, Align.MIN))
if square:
    outline = Wire(Polyline((0, 0), (80, 0), (80, 100), (0, 100), (0, 0)).edges())
else:
    outline = Wire(
        Polyline((0, 0), (80, 0), (80, 100), (50, 100)).edges()
        + [RadiusArc((50, 100), (0, 50), -50)]
        + Polyline((0, 50), (0, 0)).edges()
    )
web = extrude(Plane.XZ * Face(outline), 10, both=True)
body = hub + web
assert len(body.solids()) == 1
print("body", body.volume)

z = math.sqrt(40**2 - 10**2)


def junction(shape, y):
    return [
        e
        for e in shape.edges()
        if e.geom_type == GeomType.LINE
        and abs(e.length - 80) < 1e-6
        and all(abs(p.Y - y) < 1e-6 and abs(p.Z - z) < 1e-6 for p in (e @ 0, e @ 1))
    ]


plus, minus = junction(body, 10), junction(body, -10)
assert len(plus) == 1 and len(minus) == 1, (len(plus), len(minus))
if square:
    result = fillet(plus + minus, R)
else:
    try:
        fillet(plus + minus, R)
        print("one call works")
    except Exception as e:
        print("one call fails:", e)
    a = fillet(plus, R)
    again = junction(a, -10)
    assert len(again) == 1, len(again)
    result = fillet(again, R)
