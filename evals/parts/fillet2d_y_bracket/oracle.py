# Y bracket 8 thick (like ModelMania 2010 Phase 1): hub r 20 at the origin, three arms 16
# wide at 90, 210 and 330 degrees to end bosses r 12 at distance 60. The outline is the 2D
# union of circles and arm polygons; every corner of the outline is rounded r 4.
import math

from build123d import BuildSketch, Circle, Locations, Polygon, extrude, fillet

with BuildSketch() as outline:
    Circle(20)
    for deg in (90, 210, 330):
        d = (math.cos(math.radians(deg)), math.sin(math.radians(deg)))
        n = (-d[1], d[0])
        Polygon(
            (8 * n[0], 8 * n[1]),
            (60 * d[0] + 8 * n[0], 60 * d[1] + 8 * n[1]),
            (60 * d[0] - 8 * n[0], 60 * d[1] - 8 * n[1]),
            (-8 * n[0], -8 * n[1]),
            align=None,
        )
        with Locations((60 * d[0], 60 * d[1])):
            Circle(12)
    fillet(outline.vertices(), 4)

result = extrude(outline.sketch, 8)
