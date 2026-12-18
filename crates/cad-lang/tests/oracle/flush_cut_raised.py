# T083 oracle. Plate 60 x 30 x 10 (x 0..60, y 0..30, z 0..10) joined with a cylinder r15,
# axis along Y through (60, *, 20), y 0..30. A window box x 30..55, y 10..20, z -8..12 is
# cut: its top lies 2 above the plate top, so the cut face does not lie on the plate-top
# plane. Fillet R1 of every edge of the faces the cut made.
# Run: cd oracle && uv run measure.py ../crates/cad-lang/tests/oracle/flush_cut_raised.py
from build123d import Align, Axis, Box, Cylinder, Pos, Rot, fillet

MIN = (Align.MIN, Align.MIN, Align.MIN)
plate = Box(60, 30, 10, align=MIN)
boss = Pos(60, 0, 20) * Rot(-90, 0, 0) * Cylinder(15, 30, align=(Align.CENTER, Align.CENTER, Align.MIN))
body = plate + boss
cutter = Pos(30, 10, -8) * Box(25, 10, 20, align=MIN)
win = body - cutter


def on_cutter(face):
    """The face lies on one of the cutter's side planes or its top."""
    c = face.center()
    b = face.bounding_box()
    flat = lambda lo, hi: abs(lo - hi) < 1e-6
    return (
        (flat(b.min.X, b.max.X) and abs(c.X - 30) < 1e-6)
        or (flat(b.min.X, b.max.X) and abs(c.X - 55) < 1e-6)
        or (flat(b.min.Y, b.max.Y) and abs(c.Y - 10) < 1e-6)
        or (flat(b.min.Y, b.max.Y) and abs(c.Y - 20) < 1e-6)
        or (flat(b.min.Z, b.max.Z) and abs(c.Z - 12) < 1e-6)
    )


edges = {e for f in win.faces() if on_cutter(f) for e in f.edges()}
print("edges", len(edges))
result = fillet(list(edges), 1)
