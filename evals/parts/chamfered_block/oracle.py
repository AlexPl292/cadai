# Block 30 x 20 x 10 with the 4 edges of its top face chamfered 2.
from build123d import Align, Axis, Box

block = Box(30, 20, 10, align=Align.MIN)
result = block.solid().chamfer(2, None, block.edges().group_by(Axis.Z)[-1])
# Analytic cross-check: V = 6000 - (2^2/2)*100 + 4*(2^3/3) = 5810.667 (mitred corners).
