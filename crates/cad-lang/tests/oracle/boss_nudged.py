# T247 oracle: the reproducer R with the boss moved 0.001 down (axis z = 16.999), native
# build123d. Box 60 x 24 x 30 on z = 0, R6 on its top edges, a cylinder r13 along Y from
# y = -20 to 20 with its axis at z = 16.999, fused; R3 on every non-seam edge of the
# boss's faces (its cylinder faces and end discs). ZC: boss axis height, RB: boss radius.
# Run:
#   cd oracle && uv run measure.py ../crates/cad-lang/tests/oracle/boss_nudged.py
#   cd oracle && ZC=17 RB=12.999 uv run measure.py ../crates/cad-lang/tests/oracle/boss_nudged.py
# At ZC=17 RB=13 (nominal R) build123d's fillet fails too.
import os
from build123d import Axis, Box, Cylinder, GeomType, Pos, Rot, fillet

zc = float(os.environ.get("ZC", "16.999"))
rb = float(os.environ.get("RB", "13"))
body = Pos(0, 0, 15) * Box(60, 24, 30)
rounded = fillet(body.edges().group_by(Axis.Z)[-1], 6)
boss = Pos(0, 0, zc) * Rot(90, 0, 0) * Cylinder(rb, 40)
withboss = rounded + boss


def is_boss_face(f):
    if f.geom_type == GeomType.CYLINDER:
        return abs(f.radius - rb) < 1e-6
    return f.geom_type == GeomType.PLANE and abs(abs(f.center().Y) - 20) < 1e-6


faces = withboss.faces()
picked = []
for e in withboss.edges():
    adj = [f for f in faces if any(e.is_same(g) for g in f.edges())]
    if len(adj) == 2 and not adj[0].is_same(adj[1]) and any(is_boss_face(f) for f in adj):
        picked.append(e)
print("picked", len(picked), "withboss volume", withboss.volume)
result = fillet(picked, 3)
