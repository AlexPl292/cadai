# T092 oracle. A ring (outer radius 30, inner 25, z = 0..20) with a window through its wall:
# z = 5..15 over the angles -45..45 degrees. The window end at -45 degrees gets a full round:
# a half round of radius 5 (half the window height) in the window, tangent to the window
# floor and roof and to the end face middle, ending on the two ring cylinders.
# Built as w + ((prism in front of the end face) ∩ ring − cylinder of radius 5).
# Run: cd oracle && uv run measure.py ../crates/cad-lang/tests/oracle/full_round_window.py
import math

from build123d import Align, Box, Cylinder, Plane, Pos, Rot, Vector

ring = Cylinder(30, 20, align=(Align.CENTER, Align.CENTER, Align.MIN)) - Cylinder(
    25, 20, align=(Align.CENTER, Align.CENTER, Align.MIN)
)
# The window: the 90 degree sector of radius 31 (> 30) from -45 to 45, z = 5..15.
sector = Cylinder(31, 10, arc_size=90, align=None)  # axis Z, angles 0..90, z = 0..10
w = ring - Pos(0, 0, 5) * Rot(0, 0, -45) * sector

# Local frame at the end face (-45 degrees): r = radial unit, n = into the window (the end
# face's outward normal), z up.
a = math.radians(-45)
r = Vector(math.cos(a), math.sin(a), 0)
n = Vector(-math.sin(a), math.cos(a), 0)
# Prism: 0..5 in front of the face (along n), radial 0..40, z = 5..15.
prism = Plane(origin=(0, 0, 5), x_dir=r, z_dir=Vector(0, 0, 1)) * Box(
    40, 5, 10, align=(Align.MIN, Align.MIN, Align.MIN)
)
# Local y of that plane = z × x = n, so the box lies in front of the face.
axis_point = n * 5 + Vector(0, 0, 10)
cylinder = Plane(origin=axis_point, z_dir=r) * Cylinder(
    5, 100, align=(Align.CENTER, Align.CENTER, Align.MIN)
)
result = w + ((prism & ring) - cylinder)
