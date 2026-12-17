# Clamp plate 60 × 30 × 12 (like the ModelMania 2023 lugs): a hex pocket (circumscribed
# Ø11, 6 deep, one vertex on +X) over a Ø6.6 through hole at (15, 15), and a counterbored
# slot at (45, 15): a 6.6 wide slot, arc centres 8 apart along X, through, under an 11 wide
# slot of the same centres, 6 deep.
from build123d import (
    Align,
    Box,
    BuildPart,
    BuildSketch,
    Circle,
    Locations,
    Mode,
    Plane,
    RegularPolygon,
    SlotCenterToCenter,
    extrude,
)

with BuildPart() as part:
    Box(60, 30, 12, align=(Align.MIN, Align.MIN, Align.MIN))
    with BuildSketch(Plane.XY.offset(12)):
        with Locations((15, 15)):
            RegularPolygon(5.5, 6)
        with Locations((45, 15)):
            SlotCenterToCenter(8, 11)
    extrude(amount=-6, mode=Mode.SUBTRACT)
    with BuildSketch(Plane.XY.offset(12)):
        with Locations((15, 15)):
            Circle(3.3)
        with Locations((45, 15)):
            SlotCenterToCenter(8, 6.6)
    extrude(amount=-12, mode=Mode.SUBTRACT)

result = part
