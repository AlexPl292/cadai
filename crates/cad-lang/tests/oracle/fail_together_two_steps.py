# T208 oracle: the ModelMania 2023 P1 reduction (ring, an arm tangent to it, an ear) filleted
# in two stages. Body, built here as in the cadai model:
#   ring = extrude(circle(25, plane=XZ), 30, symmetric=true)
#   arm = extrude(circle(15, at=[-50.5, 0]) + rect(50.5, 30).move(-50.5, -15), 15).move(0, 0, -25)
#   ear = extrude(circle(12.5, at=[30, 0]) + rect(30, 25).move(0, -12.5), 30).move(0, 0, -15)
#   body = ring + arm + ear
# (cadai's XZ plane has its normal along -Y; the ring is symmetric in Y, so the side does not
# matter. cadai rects start at the given corner.)
# Stage 1: fillet R of the convex sharp edges of the body.
# Stage 2: fillet R of the edges of stage 1 that lie on the concave sharp edges of the body
# (both ends on one of them, same curve type).
# Convexity at the middle of an edge: with n1, n2 the outward normals of its two faces and d1
# the direction from the edge into face 1 (perpendicular to the edge), the edge is convex
# when d1 · n2 < 0. An edge whose normals agree is smooth (no corner).
# Run: cd oracle && R=2 uv run measure.py \
#   ../crates/cad-lang/tests/oracle/fail_together_two_steps.py
import os

from build123d import (
    Circle,
    GeomType,
    Plane,
    Pos,
    Rectangle,
    Vertex,
    Align,
    extrude,
    fillet,
)

r = float(os.environ.get("R", "2"))
TOL = 1e-6
corner = (Align.MIN, Align.MIN)

ring = extrude(Plane.XZ * Circle(25), 15, both=True)
arm = Pos(0, 0, -25) * extrude(
    Pos(-50.5, 0) * Circle(15) + Pos(-50.5, -15) * Rectangle(50.5, 30, align=corner), 15
)
ear = Pos(0, 0, -15) * extrude(
    Pos(30, 0) * Circle(12.5) + Pos(0, -12.5) * Rectangle(30, 25, align=corner), 30
)
body = ring + arm + ear


def kind(shape, e):
    faces = [f for f in shape.faces() if any(e.is_same(x) for x in f.edges())]
    if len(faces) != 2:
        return None
    p = e.position_at(0.5)
    t = e.tangent_at(0.5)
    n1 = faces[0].normal_at(p)
    n2 = faces[1].normal_at(p)
    if (n1 - n2).length < 1e-6:
        return "smooth"
    d1 = t.cross(n1)
    # d1 points into face 1 when the point a little along it lies on that face.
    if faces[0].distance_to(p + d1 * 1e-3) > faces[0].distance_to(p - d1 * 1e-3):
        d1 = -d1
    return "convex" if d1.dot(n2) < 0 else "concave"


kinds = [(e, kind(body, e)) for e in body.edges()]
convex = [e for e, k in kinds if k == "convex"]
concave = [e for e, k in kinds if k == "concave"]
assert len(kinds) == 24, len(kinds)
assert len(convex) == 14, len(convex)
assert len(concave) == 5, len(concave)

a = fillet(convex, r)


def on(p, e):
    return Vertex(p.X, p.Y, p.Z).distance_to(e) <= TOL


again = [
    n
    for n in a.edges()
    if any(
        n.geom_type == o.geom_type and on(n.position_at(0), o) and on(n.position_at(1), o)
        for o in concave
    )
]
assert again, "no stage 2 edges"
print(len(again), "stage 2 edges")
result = fillet(again, r)
