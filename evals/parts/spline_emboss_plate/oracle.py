# Plate 60 × 40 × 5 with an embossed smooth outline (3 high) on top: a straight base from
# (20, 8) to (40, 8), then a spline through (50, 20), (30, 32), (10, 20) back to (20, 8);
# both spline end tangents point along +X, so the outline is smooth at both joints.
from build123d import (
    Align,
    Box,
    BuildLine,
    BuildPart,
    BuildSketch,
    Line,
    Plane,
    Spline,
    extrude,
    make_face,
)

with BuildPart() as part:
    Box(60, 40, 5, align=(Align.MIN, Align.MIN, Align.MIN))
    with BuildSketch(Plane.XY.offset(5)):
        with BuildLine():
            Line((20, 8), (40, 8))
            Spline((40, 8), (50, 20), (30, 32), (10, 20), (20, 8), tangents=((1, 0), (1, 0)))
        make_face()
    extrude(amount=3)

result = part
