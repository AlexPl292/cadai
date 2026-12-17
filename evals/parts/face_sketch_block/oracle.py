# Block 60 x 40 x 20, every feature sketched on a face of the part before it:
# boss r=8 h=10 on the top face at (20, 20);
# window pocket 8 deep in the +X face: y 15..25, z 5..12;
# through hole r=3 in the -Y face at x = 10, z = 10, along +Y.
from build123d import Align, Axis, Box, Cylinder, Pos

MIN = (Align.MIN, Align.MIN, Align.MIN)
block = Box(60, 40, 20, align=MIN)
boss = Pos(20, 20, 20) * Cylinder(8, 10, align=(Align.CENTER, Align.CENTER, Align.MIN))
window = Pos(52, 15, 5) * Box(8, 10, 7, align=MIN)
hole = Pos(10, 20, 10) * Cylinder(3, 40).rotate(Axis.X, 90)
result = block + boss - window - hole
# Analytic cross-check: V = 48000 + 640*pi - 8*10*7 - 9*pi*40 = 47440 + 280*pi.
