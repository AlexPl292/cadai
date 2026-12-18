# T103/T105 oracle. Plate 80 x 80 x 12 (centred in x, y; z 0..12) with a pocket circle R20
# at (POCKET_X, 0), 9 deep (floor z = 3). The rim of the pocket on the top face is rounded
# R1, then a hub cylinder R11 standing on the floor (z 3..12) is added: the round ends
# inside it. POCKET_X is 18 unless the environment sets it. HUB=cone (T107) adds a drafted
# hub instead: a cone r 13 at z 3 to r 11 at z 12.
# Run: cd oracle && POCKET_X=16 uv run measure.py ../crates/cad-lang/tests/oracle/rim_before_hub.py
import os

from build123d import (
    Align,
    Box,
    BuildSketch,
    Circle,
    Cone,
    Cylinder,
    GeomType,
    Locations,
    Plane,
    Pos,
    extrude,
    fillet,
)

plate = Box(80, 80, 12, align=(Align.CENTER, Align.CENTER, Align.MIN))
with BuildSketch(Plane.XY.offset(3)) as s:
    with Locations((float(os.environ.get("POCKET_X", "18")), 0)):
        Circle(20)
p0 = plate - extrude(s.sketch, 30)
rims = [
    e
    for e in p0.edges()
    if e.geom_type == GeomType.CIRCLE and abs(e.radius - 20) < 1e-9 and e.center().Z > 11.5
]
assert len(rims) == 1, rims
o = fillet(rims, 1)
align = (Align.CENTER, Align.CENTER, Align.MIN)
if os.environ.get("HUB", "cylinder") == "cone":
    hub = Pos(0, 0, 3) * Cone(13, 11, 9, align=align)
else:
    hub = Pos(0, 0, 3) * Cylinder(11, 9, align=align)
result = o + hub
