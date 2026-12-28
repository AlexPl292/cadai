# T296 oracle: the reproducer of `boss_ring_merged_wall.rs` (ModelMania 2013 P2, bench run
# 2026-12-28-2354), the concave R1.5 round where the arm's underside (the plane z = 0, normal
# -Z) meets the R20 boss wall below it.
# Input: cadai's STEP export of `f1` (`cad export f1.cad f1.step`, re-read and compared by
# cadai), passed in the env var F1. Only the input solid comes from cadai. OCP cannot round
# these edges (BRepFilletAPI_MakeFillet fails on them: the arm sides run tangent into the
# boss), so build123d builds the round as its definition says:
# - selected: the circle edges of radius 20 about the Z axis at z = 0 that bound a plane
#   face (the concave ones; the other two bound two cylinder faces): 5, all on one plane face;
# - the round: the section between the corner (r, z) = (20, 0) and the R1.5 arc tangent to
#   the wall r = 20 and the plane z = 0 (the 1.5 × 1.5 square [20, 21.5] × [-1.5, 0] less the
#   disc about (21.5, -1.5)), revolved about the Z axis, clipped to that plane face's outline
#   extruded down by 2, added to `f1`.
# Run: cd oracle && F1=<f1.step> uv run measure.py \
#   ../crates/cad-lang/tests/oracle/boss_ring_merged_wall.py
# Cross-check: T296_CHECK=1 F1=<f1.step> uv run python ../crates/cad-lang/tests/oracle/\
# boss_ring_merged_wall.py prints the clipped ring volume as a polar sum over the plane face
# (the section height at each radius times the area, points classified on the face).
import math
import os

from build123d import (
    Axis,
    Circle,
    GeomType,
    Plane,
    Pos,
    Rectangle,
    Vector,
    extrude,
    import_step,
    revolve,
)

R = 20.0  # boss radius
r = 1.5  # round radius

f1 = import_step(os.environ["F1"])
assert len(f1.solids()) == 1, len(f1.solids())
f1 = f1.solids()[0]


def faces_of(edge):
    return [f for f in f1.faces() if any(edge.is_same(x) for x in f.edges())]


selected = [
    e
    for e in f1.edges()
    if e.geom_type == GeomType.CIRCLE
    and abs(e.radius - R) < 1e-6
    and abs(e.arc_center.Z) < 1e-6
    and abs(e.arc_center.X) < 1e-6
    and abs(e.arc_center.Y) < 1e-6
    and any(f.geom_type == GeomType.PLANE for f in faces_of(e))
]
assert len(selected) == 5, len(selected)
planes = []
for e in selected:
    for f in faces_of(e):
        if f.geom_type == GeomType.PLANE and not any(f.is_same(p) for p in planes):
            planes.append(f)
assert len(planes) == 1, len(planes)
plane = planes[0]
assert abs(plane.normal_at().Z + 1) < 1e-9

square = Plane.XZ * Pos(R + r / 2, -r / 2) * Rectangle(r, r)
disc = Plane.XZ * Pos(R + r, -r) * Circle(r)
ring = revolve(square - disc, Axis.Z, 360)
prism = extrude(plane, 2.0, dir=(0, 0, -1))
clipped = ring & prism
result = f1 + clipped

if os.environ.get("T296_CHECK"):
    from OCP.BRepClass import BRepClass_FaceClassifier
    from OCP.gp import gp_Pnt
    from OCP.TopAbs import TopAbs_IN, TopAbs_ON

    # Height of the round above the plane at radius rho (20 <= rho <= 21.5).
    def height(rho):
        return r - math.sqrt(max(0.0, r * r - (R + r - rho) ** 2))

    n_rho, n_phi = 60, 6000
    d_rho, d_phi = r / n_rho, 2 * math.pi / n_phi
    total = 0.0
    for j in range(n_phi):
        phi = (j + 0.5) * d_phi
        c, s = math.cos(phi), math.sin(phi)
        for i in range(n_rho):
            rho = R + (i + 0.5) * d_rho
            cls = BRepClass_FaceClassifier(plane.wrapped, gp_Pnt(rho * c, rho * s, 0.0), 1e-9)
            if cls.State() in (TopAbs_IN, TopAbs_ON):
                total += height(rho) * rho * d_rho * d_phi
    print("clipped ring (polar sum):", total)
    print("clipped ring (build123d):", clipped.volume)
    print("f1:", f1.volume, "result:", result.volume)
