# T202 oracle: the reduced ModelMania 2003 joint (T175/T177) chamfered in two stages.
# Body, built here as in the cadai model:
#   sph = sphere(35).move(110, 50, 25) & box(80, 80, 50).move(70, 10, 0)
#   slab = box(110, 40, 10).move(0, 10, 40)
#   body = sph + slab
# (cadai boxes start at the origin corner).
# Stage 1: chamfer DIST of the concave edges of the selection (bbox min x >= 70, min z >= 1):
# the slab/sphere intersection circles (r 35 in x = 110 and y = 50, r 31.6228 in z = 40).
# Stage 2: chamfer DIST of the edges of stage 1 that lie on the convex selected edges (both
# ends on one of them, same curve type): the slab end lines at x = 110 and the r 24.4949 arcs
# on the top plane z = 50.
# Run: cd oracle && DIST=2 uv run measure.py \
#   ../crates/cad-lang/tests/oracle/joint_chamfer_two_steps.py
import os

from build123d import Align, Box, GeomType, Pos, Sphere, Vertex, chamfer

corner = (Align.MIN, Align.MIN, Align.MIN)
sph = Pos(110, 50, 25) * Sphere(35) & Pos(70, 10, 0) * Box(80, 80, 50, align=corner)
slab = Pos(0, 10, 40) * Box(110, 40, 10, align=corner)
body = sph + slab
dist = float(os.environ.get("DIST", "2"))
TOL = 1e-6


def selected(shape):
    out = []
    for e in shape.edges():
        bb = e.bounding_box()
        if bb.min.X >= 70 - TOL and bb.min.Z >= 1 - TOL:
            out.append(e)
    return out


def is_concave(e):
    if e.geom_type != GeomType.CIRCLE:
        return False
    return abs(e.radius - 35) < 1e-3 or abs(e.radius - 31.6227766) < 1e-3


def is_convex(e):
    if e.geom_type == GeomType.LINE:
        return True
    return e.geom_type == GeomType.CIRCLE and abs(e.radius - 24.4948974) < 1e-3


sel = selected(body)
concave = [e for e in sel if is_concave(e)]
# The r 35 circle in y = 50 that is the sphere's own seam (center x > 110) is not a corner.
concave = [e for e in concave if e.center().X < 110 + TOL or abs(e.radius - 35) >= 1e-3]
convex = [e for e in sel if is_convex(e)]
assert len(concave) == 3, concave
assert len(convex) == 5, convex

a = chamfer(concave, dist)


def on(p, e):
    return Vertex(p.X, p.Y, p.Z).distance_to(e) <= TOL


again = [
    n
    for n in a.edges()
    if any(
        n.geom_type == o.geom_type and on(n.position_at(0), o) and on(n.position_at(1), o)
        for o in convex
    )
]
assert len(again) == 5, again
result = chamfer(again, dist)
