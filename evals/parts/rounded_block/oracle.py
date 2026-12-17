# Cube 20 centered at the origin, intersected with a sphere r=13 at the origin,
# then rotated 30 degrees about the Z axis.
from build123d import Align, Axis, Box, Sphere

cube = Box(20, 20, 20, align=Align.CENTER)
result = (cube & Sphere(13)).rotate(Axis.Z, 30)
