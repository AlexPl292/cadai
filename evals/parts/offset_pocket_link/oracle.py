# Link plate 10 thick: circle r 20 at (0, 0), circle r 12 at (60, 0), joined by a bar
# x 0..60, y -8..8. A pocket 7 deep follows the outline with a wall of 3 (outline offset
# inward by 3, round joins).
from build123d import Align, Axis, Box, Cylinder, Kind, Plane, Pos, extrude, offset

MIN = Align.MIN
CEN = (Align.CENTER, Align.CENTER, Align.MIN)
plate = (
    Cylinder(20, 10, align=CEN)
    + Pos(60, 0, 0) * Cylinder(12, 10, align=CEN)
    + Pos(0, -8, 0) * Box(60, 16, 10, align=MIN)
)
top = plate.faces().sort_by(Axis.Z)[-1]
inner = offset(top, -3, kind=Kind.ARC)
result = plate - extrude(inner, 7, dir=(0, 0, -1))
