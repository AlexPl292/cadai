# T123 oracle. A plate, an obround boss (hull of a circle R20 at the origin and two circles
# of radius BOSS_R at (0, +-23)) and a hemisphere R35 (flat face on z = 0) fused into one
# part; all three have a face on z = 0. At BOSS_R = 11.999 the boss ends lie 0.001 inside
# the sphere equator. FILLET=1 rounds the plate's two edges on z = 0 with x < -36 by R3.
# Run: cd oracle && BOSS_R=11.999 FILLET=1 uv run measure.py \
#   ../crates/cad-lang/tests/oracle/union_near_tangent.py
import os

from build123d import Box, Circle, Pos, Sphere, extrude, make_hull

boss_r = float(os.environ["BOSS_R"])
rounded = os.environ.get("FILLET", "0") == "1"

hub = Sphere(35) & Pos(0, 0, 20) * Box(80, 80, 40)
circles = [Circle(20), Pos(0, 23) * Circle(boss_r), Pos(0, -23) * Circle(boss_r)]
boss = extrude(make_hull([e for c in circles for e in c.edges()]), 50)
plate = Pos(-30, -30, 5) * Box(100, 20, 10)
result = plate + boss + hub
if rounded:
    edges = [e for e in result.edges() if abs(e.center().Z) < 0.01 and e.center().X < -36]
    assert len(edges) == 2, f"expected the 2 plate edges on z = 0, got {len(edges)}"
    result = result.fillet(3, edges)
