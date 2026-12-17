# Plate 80 x 30 x 6 centered at the origin with a 3 x 1 row of through slots along X,
# 20 apart, the middle one at the origin. Slot: 4 wide, 16 long overall (centres 12 apart)
# along Y.
from build123d import Box, GridLocations, SlotCenterToCenter, extrude, Plane

plate = Box(80, 30, 6)
slot = extrude(Plane.XY.offset(-10) * SlotCenterToCenter(12, 4, rotation=90), amount=20)
result = plate
for loc in GridLocations(20, 0, 3, 1):
    result = result - loc * slot
# Analytic cross-check: slot area = 4*12 + pi*2^2 = 48 + 4*pi;
# V = 80*30*6 - 3*6*(48 + 4*pi) = 14400 - 864 - 72*pi = 13536 - 72*pi.
