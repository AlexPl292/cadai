# T092 oracle. A plate 60 x 40 x 5 (top at z = 0), a round boss of radius 10 (z = 0..20) at
# the origin, and a rib 6 wide (y = -3..3) and 10 high (z = 0..10) from x = 5 to x = 35. The
# rib starts inside the boss, so its top ends on the boss cylinder. The rib top gets a full
# round: a half cylinder of radius 3 along X, axis at y = 0, z = 7, ending on the boss
# cylinder and the rib end plane x = 35.
# Built as plate + boss + (rib ∩ (region below z = 7 ∪ cylinder)).
# Run: cd oracle && uv run measure.py ../crates/cad-lang/tests/oracle/full_round_boss.py
from build123d import Align, Box, Cylinder, Plane, Pos

MIN = (Align.MIN, Align.MIN, Align.MIN)
plate = Pos(-20, -20, -5) * Box(60, 40, 5, align=MIN)
boss = Cylinder(10, 20, align=(Align.CENTER, Align.CENTER, Align.MIN))
rib = Pos(5, -3, 0) * Box(30, 6, 10, align=MIN)
below = Pos(0, -50, -50) * Box(100, 100, 57, align=MIN)
cylinder = Plane(origin=(0, 0, 7), z_dir=(1, 0, 0)) * Cylinder(
    3, 100, align=(Align.CENTER, Align.CENTER, Align.MIN)
)
result = plate + boss + (rib & (below + cylinder))
