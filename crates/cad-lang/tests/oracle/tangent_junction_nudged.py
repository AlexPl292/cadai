# T077 oracle. Plate 100 x 24.8 x 6 (x 0..100, y -12.4..12.4, z 0..6) joined with a boss
# cylinder r12.5, h20 at (100, 0): the plate sides lie 0.1 inside the boss wall and meet it
# at a clear angle (acos(12.4 / 12.5) = 7.3 deg), off the tangency. Fillet R2 of the three
# plate top lines at z = 6.
# Run: cd oracle && uv run measure.py ../crates/cad-lang/tests/oracle/tangent_junction_nudged.py
from build123d import Align, Box, Cylinder, GeomType, Pos, fillet

plate = Pos(0, -12.4, 0) * Box(100, 24.8, 6, align=(Align.MIN, Align.MIN, Align.MIN))
boss = Pos(100, 0, 0) * Cylinder(12.5, 20, align=(Align.CENTER, Align.CENTER, Align.MIN))
body = plate + boss


def at_z6(e):
    b = e.bounding_box()
    return abs(b.min.Z - 6) < 1e-6 and abs(b.max.Z - 6) < 1e-6


lines = [e for e in body.edges() if at_z6(e) and e.geom_type == GeomType.LINE]
assert len(lines) == 3, [e.length for e in lines]
result = fillet(lines, 2)
