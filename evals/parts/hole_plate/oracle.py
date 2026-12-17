# Plate 80 x 50 x 12 with four holes:
# counterbore at (20, 25) on top: d 6.6 through, cbore d 11 x 6.4;
# countersink at (60, 25) on top: d 6 through, csk d 12, 90 degrees;
# blind at (40, 25) on top: d 5 x 8 deep, flat bottom;
# blind in the front face y = 0 at (40, 6): d 4 x 15 deep, along +Y.
from build123d import (
    Align,
    Box,
    BuildPart,
    CounterBoreHole,
    CounterSinkHole,
    Hole,
    Location,
    Locations,
)

with BuildPart() as p:
    Box(80, 50, 12, align=Align.MIN)
    with Locations(Location((20, 25, 12))):
        CounterBoreHole(radius=3.3, counter_bore_radius=5.5, counter_bore_depth=6.4)
    with Locations(Location((60, 25, 12))):
        CounterSinkHole(radius=3, counter_sink_radius=6, counter_sink_angle=90)
    with Locations(Location((40, 25, 12))):
        Hole(radius=2.5, depth=8)
    # Rotating +90 degrees about X turns local +Z into -Y; a hole cuts along local -Z = +Y.
    with Locations(Location((40, 0, 6), (90, 0, 0))):
        Hole(radius=2, depth=15)
result = p.part
# Analytic cross-check: 48000 - pi*(5.5^2*6.4 + 3.3^2*5.6) - pi*(63 + 9*9) - pi*6.25*8
# - pi*4*15 = 48000 - 508.584*pi.
