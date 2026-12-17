# Plate 40 × 30 × 6 with a tube (outer r 3, inner r 2) swept from the top face at (10, 15):
# straight up 15, a quarter bend of radius 10 toward +X (centre (20, 15, 21)), then 10 along +X.
import math

from build123d import Align, Box, Circle, Edge, Plane, Pos, Wire, sweep

top = Plane.XY.offset(6)
ring = top * Pos(10, 15) * Circle(3) - top * Pos(10, 15) * Circle(2)
c45 = math.cos(math.radians(45))
route = Wire(
    [
        Edge.make_line((10, 15, 6), (10, 15, 21)),
        Edge.make_three_point_arc(
            (10, 15, 21), (20 - 10 * c45, 15, 21 + 10 * c45), (20, 15, 31)
        ),
        Edge.make_line((20, 15, 31), (30, 15, 31)),
    ]
)
plate = Box(40, 30, 6, align=(Align.MIN, Align.MIN, Align.MIN))
result = plate + sweep(ring, route)
# Analytic cross-check: plate 7200, tube annulus area 5π along length 15 + 5π + 10
# (Pappus for the bend): V = 7200 + 5π · (25 + 5π).
