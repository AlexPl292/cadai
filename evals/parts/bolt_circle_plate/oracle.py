# Plate 100 x 100 x 10 centered at the origin with 6 through holes r=4 on a bolt circle
# r=35 about Z, the first hole on +X.
from build123d import Box, Cylinder, PolarLocations

plate = Box(100, 100, 10)
holes = [loc * Cylinder(4, 20) for loc in PolarLocations(35, 6)]
result = plate
for hole in holes:
    result = result - hole
# Analytic cross-check: V = 100*100*10 - 6*pi*4^2*10 = 100000 - 960*pi.
