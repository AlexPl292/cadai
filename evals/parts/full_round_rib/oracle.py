# Plate 40 x 20 x 5 (top at z = 0) with a triangular rib (XZ triangle (5,0), (35,0), (5,20),
# 4 thick toward -Y). The rib's sloped top is a full round: a half cylinder of radius 2
# (half the rib width) tangent to both rib sides, its axis 2 below the slope, cut to the rib
# ends. Built as rib ∩ (region below the axis plane ∪ cylinder), then fused to the plate.
from build123d import Align, Box, Cylinder, Plane, Polygon, Vector, extrude

plate = Box(40, 20, 5, align=Align.MIN).translate((0, -12, -5))
rib = extrude(Plane.XZ * Polygon((5, 0), (35, 0), (5, 20), align=None), 4)

t = Vector(30, 0, -20).normalized()  # along the slope, apex to toe
n = Vector(2, 0, 3).normalized()  # outward normal of the slope
mid = Vector(20, -2, 10)  # middle of the sloped face (y = -2 is the rib mid-plane)
axis_point = mid - n * 2
cylinder = Plane(origin=axis_point, z_dir=t) * Cylinder(2, 200)
below = Plane(origin=axis_point, x_dir=t, z_dir=n) * Box(
    200, 200, 200, align=(Align.CENTER, Align.CENTER, Align.MAX)
)
result = plate + (rib & (below + cylinder))
# Analytic cross-check: the band 0 <= d <= 2 below the slope, clipped by x = 5 and z = 0, has
# length L(1 - d/h) at depth d (L = sqrt(1300) slope length, h = 600/L triangle height); the
# removed width there is 4 - 2*sqrt(4 - (2 - d)^2). Removed volume (midpoint rule, 2e5 steps)
# 60.23888122, so V = 4000 + 1200 - 60.23888122 = 5139.76111878.
