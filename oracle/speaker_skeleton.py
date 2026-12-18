# T106 oracle: skeleton variant A of bench/tasks/speaker-wall-mount, built as prompt.md
# (ВЕРСИИ → Скелет) specifies it. Units mm; wall z = 0, room z > 0, Y up.
# - Top plane: normal n = (110, -50, 146.63)/190 (normalized), through P = (0, 0, 75.3).
# - Footprint: x in [-27, 27], y in [-60, 30], vertical corners R6.
# - Plate: the solid wedge between the top plane and the parallel plane 3 below (along n).
# - Posts: vertical cylinders D16 from z = 0 to the top plane at (0, -35), (0, 15), (+-17, -10).
# - Peg along n from P: D4.2 from 4 below the face to 3 above it, cone D4.2 -> D8.5 over 2.15,
#   head D8.5 x 1.5.
# - Bump recesses: D16, 2 deep along n; centres P + 25 u +- 32 s (u = Y projected on the
#   face plane, s = the in-plane side direction).
# - Screw holes at (0, -35), (0, 15): vertical D6 through; flat counterbore D11 whose floor is
#   12 below the top face at the hole axis.
# Variant B is the mirror in x; its volume is printed to stderr for the cross-check.
# Run: cd oracle && uv run measure.py speaker_skeleton.py
import sys

from build123d import (
    Align,
    Box,
    Cone,
    Cylinder,
    Plane,
    Pos,
    RectangleRounded,
    Vector,
    extrude,
    mirror,
)

N = Vector(110, -50, 146.63).normalized()
P = Vector(0, 0, 75.3)
PLATE = 3.0
POSTS = [(0, -35), (0, 15), (-17, -10), (17, -10)]
HOLES = [(0, -35), (0, 15)]
BIG = 1000.0


def z_top(x, y):
    """Height of the top plane above (x, y)."""
    return P.Z - (N.X * (x - P.X) + N.Y * (y - P.Y)) / N.Z


def on_n(origin):
    """A plane at `origin` whose z axis is the face normal."""
    return Plane(origin=origin, z_dir=N)


footprint = extrude(Pos(0, -15) * RectangleRounded(54, 90, 6), 200)
below_top = on_n(P) * Box(BIG, BIG, BIG, align=(Align.CENTER, Align.CENTER, Align.MAX))
plate_slab = on_n(P) * Box(BIG, BIG, PLATE, align=(Align.CENTER, Align.CENTER, Align.MAX))

body = footprint & plate_slab
for x, y in POSTS:
    body = body + (Pos(x, y, 0) * Cylinder(8, 200, align=(Align.CENTER, Align.CENTER, Align.MIN)) & below_top)

peg = on_n(P - N * 4) * Cylinder(2.1, 7, align=(Align.CENTER, Align.CENTER, Align.MIN))
peg = peg + on_n(P + N * 3) * Cone(2.1, 4.25, 2.15, align=(Align.CENTER, Align.CENTER, Align.MIN))
peg = peg + on_n(P + N * 5.15) * Cylinder(4.25, 1.5, align=(Align.CENTER, Align.CENTER, Align.MIN))
body = body + peg

up = (Vector(0, 1, 0) - N * N.Y).normalized()
side = up.cross(N).normalized()
for sign in (1, -1):
    centre = P + up * 25 + side * (32 * sign)
    body = body - on_n(centre - N * 2) * Cylinder(8, 20, align=(Align.CENTER, Align.CENTER, Align.MIN))

for x, y in HOLES:
    body = body - Pos(x, y, -1) * Cylinder(3, 300, align=(Align.CENTER, Align.CENTER, Align.MIN))
    floor = z_top(x, y) - 12
    body = body - Pos(x, y, floor) * Cylinder(5.5, 100, align=(Align.CENTER, Align.CENTER, Align.MIN))

result = body
b = mirror(body, Plane.YZ)
print(f"volume A {body.volume:.6f} B {b.volume:.6f} solids {len(body.solids())}", file=sys.stderr)
print(f"recess centres {[tuple(round(c, 4) for c in P + up * 25 + side * (32 * s)) for s in (1, -1)]}", file=sys.stderr)
print(f"z_top at posts {[round(z_top(x, y), 6) for x, y in POSTS]}", file=sys.stderr)
