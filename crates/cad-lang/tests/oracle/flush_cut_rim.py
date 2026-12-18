# T083 oracle. Plate 60 x 30 x 10 (x 0..60, y 0..30, z 0..10) joined with a cylinder r15,
# axis along Y through (60, *, 20), y 0..30. A window box x 30..55, y 10..20, z -10..10 is
# cut: its top lies on the plate-top plane, so under the cylinder it leaves a ceiling face
# at z = 10. Fillet R1 of the three window rim lines on the plate top (centre x <= 45, z 10):
# the edges of the cut face under the cylinder stay sharp.
# Run: cd oracle && uv run measure.py ../crates/cad-lang/tests/oracle/flush_cut_rim.py
from build123d import Align, Box, Cylinder, GeomType, Pos, Rot, fillet

MIN = (Align.MIN, Align.MIN, Align.MIN)
plate = Box(60, 30, 10, align=MIN)
boss = Pos(60, 0, 20) * Rot(-90, 0, 0) * Cylinder(15, 30, align=(Align.CENTER, Align.CENTER, Align.MIN))
body = plate + boss
cutter = Pos(30, 10, -10) * Box(25, 10, 20, align=MIN)
win = body - cutter


def rim(e):
    b = e.bounding_box()
    c = e.center()
    in_window = 10 - 1e-6 <= c.Y <= 20 + 1e-6 and 30 - 1e-6 <= c.X <= 45
    return e.geom_type == GeomType.LINE and abs(b.min.Z - 10) < 1e-6 and abs(b.max.Z - 10) < 1e-6 and in_window


edges = [e for e in win.edges() if rim(e)]
assert len(edges) == 3, [(e.center(), e.length) for e in edges]
result = fillet(edges, 1)
