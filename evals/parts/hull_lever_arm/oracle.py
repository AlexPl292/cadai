# Lever arm 6 thick (like ModelMania 2009 Phase 1): boss r 30 at (0, 0) and boss r 12.5 at
# (125, 0) joined by the two lines tangent to both circles (convex hull of the circles);
# through holes r 15 and r 6 in the bosses.
from build123d import BuildSketch, Circle, Locations, Mode, extrude, make_hull

with BuildSketch() as outline:
    Circle(30)
    with Locations((125, 0)):
        Circle(12.5)
    make_hull()
    Circle(15, mode=Mode.SUBTRACT)
    with Locations((125, 0)):
        Circle(6, mode=Mode.SUBTRACT)

result = extrude(outline.sketch, 6)
