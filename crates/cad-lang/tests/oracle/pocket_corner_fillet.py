# T078 oracle. Block 60 x 40 x 12 (x -15..45, y -20..20, z 0..12) joined with a boss
# cylinder r10, h20 at the origin. A pocket 9 deep from the top: rect 30 x 16 (x 5..35,
# y -8..8) minus the boss circle r10. Fillet R1.5 of the two vertical pocket corners at
# (6, +-8), where the pocket side walls y = +-8 meet the boss wall.
# The pocket is cut from the top down, so the boss wall face comes from the pocket tool;
# with that face OCCT's fillet works (boss rotation 0 or 90 gives the same volume).
# Set CORNERS=1 in the environment for the corner at (6, 8) only.
# Run: cd oracle && uv run measure.py ../crates/cad-lang/tests/oracle/pocket_corner_fillet.py
import os

from build123d import Align, Box, Circle, Cylinder, Location, Rectangle, extrude, fillet

base = Box(60, 40, 12).moved(Location((15, 0, 6))) + Cylinder(
    10, 20, align=(Align.CENTER, Align.CENTER, Align.MIN)
)
pocket = Rectangle(30, 16).moved(Location((20, 0))) - Circle(10)
part = base - extrude(pocket.moved(Location((0, 0, 12))), amount=-9)
corners = [(6, 8), (6, -8)][: int(os.environ.get("CORNERS", "2"))]


def at_corner(e):
    c = e.center()
    return abs(c.Z - 7.5) < 1e-6 and any(abs(c.X - x) < 1e-6 and abs(c.Y - y) < 1e-6 for x, y in corners)


edges = [e for e in part.edges() if at_corner(e)]
assert len(edges) == len(corners), edges
result = fillet(edges, 1.5)
