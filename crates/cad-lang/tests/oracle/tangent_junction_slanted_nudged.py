# T198 oracle. The slanted plate of tangent_junction.rs with its sides 0.1 inside the boss
# wall: polygon [[0, -12.4], [100, -12.4], [100, 12.4], [10, 12.4]], h 6, joined with a boss
# cylinder r12.5, h20 at (100, 0). The sides meet the boss at acos(12.4 / 12.5) = 7.3 deg, off
# the tangency, so OCCT's own fillet works. Fillet R2 of the three plate top lines at z = 6
# (two sides and the slanted end; corners at 68.2 and 111.8 deg).
# Run: cd oracle && uv run measure.py ../crates/cad-lang/tests/oracle/tangent_junction_slanted_nudged.py
from build123d import (
    Align,
    BuildLine,
    BuildPart,
    BuildSketch,
    Cylinder,
    GeomType,
    Polyline,
    Pos,
    extrude,
    fillet,
    make_face,
)

with BuildSketch() as sk:
    with BuildLine():
        Polyline((0, -12.4), (100, -12.4), (100, 12.4), (10, 12.4), close=True)
    make_face()
plate = extrude(sk.sketch, 6)
boss = Pos(100, 0, 0) * Cylinder(12.5, 20, align=(Align.CENTER, Align.CENTER, Align.MIN))
body = plate + boss


def at_z6(e):
    b = e.bounding_box()
    return abs(b.min.Z - 6) < 1e-6 and abs(b.max.Z - 6) < 1e-6


lines = [e for e in body.edges() if at_z6(e) and e.geom_type == GeomType.LINE]
assert len(lines) == 3, [e.length for e in lines]
result = fillet(lines, 2)
