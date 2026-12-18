# T095 oracle: the unfilleted body of the shallow-junction reproducer. A 20 thick web
# (XZ outline extruded y = -10..10) and a boss of radius 25, 50 long along Y, centred at
# (120, 0, 100). Outline: line x = 0 up to z = 40, R50 arc (centre (50, 40)), R200 arc
# tangent to it and to a circle of radius 24.75 at the boss centre, around that circle,
# concave arc (centre (80 + R, 40)) down to (80, 40), line x = 80, bottom line z = 0.
# The arc points are the reproducer's (circle-circle tangency, written in the test).
# Run: cd oracle && [T095_RB=24] uv run measure.py ../crates/cad-lang/tests/oracle/shallow_junction_body.py
import os

from build123d import (
    BuildLine,
    BuildSketch,
    Cylinder,
    Line,
    Plane,
    Pos,
    Rot,
    ThreePointArc,
    extrude,
    make_face,
)

PROFILES = {
    # T095_RB=24.75 (default): first reproducer
    "24.75": [
        (4.466404287400401, 60.65651619904797),
        (17.067666459261233, 77.62261829752858),
        (63.23952042935038, 107.90802176978134),
        (115.93309121027187, 124.41357722448787),
        (144.75, 100),
        (118.11795903144825, 75.32166087856208),
        (91.34672204830426, 65.98364162287164),
    ],
    # T095_RB=24: second reproducer (R200 tangent to a circle of radius 24)
    "24": [
        (4.565294762957869, 60.873130096444484),
        (17.427502400923856, 77.93458053225552),
        (63.64966391672016, 107.66967283994254),
        (116.22034189128703, 123.70051021774091),
        (144.0, 100),
        (118.45322245322245, 76.04989604989605),
        (91.41762671916194, 66.35453149956057),
    ],
}
P = PROFILES[os.environ.get("T095_RB", "24.75")]
with BuildSketch(Plane.XZ) as sketch:
    with BuildLine():
        Line((0, 0), (0, 40))
        ThreePointArc((0, 40), P[0], P[1])
        ThreePointArc(P[1], P[2], P[3])
        ThreePointArc(P[3], P[4], P[5])
        ThreePointArc(P[5], P[6], (80, 40))
        Line((80, 40), (80, 0))
        Line((80, 0), (0, 0))
    make_face()
web = extrude(sketch.sketch, 10, both=True)
boss = Pos(120, 0, 100) * Rot(90, 0, 0) * Cylinder(25, 50)
result = web + boss
