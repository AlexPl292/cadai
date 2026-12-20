from math import sqrt
from build123d import *

base = (Align.CENTER, Align.CENTER, Align.MIN)
minor = 12 - 5 * sqrt(3) / 8

# Sweep a full tooth past both ends, burying its interior in the core.
path = Helix(2, 16, minor, center=(0, 0, -2))
section = Plane.XZ * Polygon(
    (minor - .2, -2.75 - .2/sqrt(3)),
    (12, -2.125), (12, -1.875),
    (minor - .2, -1.25 + .2/sqrt(3)), align=None)
ridge = sweep(section, path=path, is_frenet=True)

thread = (Pos(Z=-3) * Cylinder(minor, 18, align=base) + ridge) & Box(28, 28, 12, align=base)
flange = Pos(Z=12) * extrude(RegularPolygon(15, 6, major_radius=False), amount=8)
body = thread + flange + Pos(Z=20) * Cylinder(5.5, 7, align=base)
for z in (27, 33, 39):
    body += Pos(Z=z) * Cone(7, 5.5, 6, align=base)
result = body - Cylinder(4, 45, align=base)

if __name__ == "__main__":
    assert result.is_valid and len(result.solids()) == 1
