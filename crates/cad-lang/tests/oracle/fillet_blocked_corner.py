# T214 oracle: the volume of an exact R2 fillet that OCCT cannot build because of one corner.
# Body, built here as in the cadai model:
#   tube = extrude(circle(25, plane=XZ) - circle(20, plane=XZ), 100, symmetric=true)
#   plan = extrude(fillet2d(polygon([[0, -51], [40, -51], [40, 10], [0, 10]]), 20, at=[0, 10]), 80).move(0, 0, -40)
#   wedge = extrude(polygon([[0, 0], [0, -40], [69.282, -40]], plane=XZ), 120, symmetric=true)
#   lower = plan & wedge
#   upper = lower.rotate(180, X)
#   hook = tube - (lower + (plan & plan.rotate(180, X)) + upper)
# (cadai's XZ plane has x_dir = X and local y = Z, as build123d's; its normal is -Y and both
# extrusions are symmetric in Y.)
# Edges: sharp, the centre of the edge at |y| <= 49.9 and x >= 10. These are the edges of
# `hook.edges(min_y=-49.9, max_y=49.9, min_x=10)`.
# The R2 value is the Lagrange interpolation of the volumes at the radii that OCCT can build.
# Every fillet must be valid with a largest tolerance <= 1e-3; volumes are Gauss-Kronrod.
# Run: cd oracle && uv run python ../crates/cad-lang/tests/oracle/fillet_blocked_corner.py
import sys
from concurrent.futures import ProcessPoolExecutor
from itertools import combinations
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[4] / "oracle"))

from build123d import Align, Axis, Box, Circle, Plane, Polygon, Pos, extrude, fillet
from OCP.BRepGProp import BRepGProp
from OCP.GProp import GProp_GProps
from OCP.ShapeAnalysis import ShapeAnalysis_ShapeTolerance

RADII = [1.94, 1.96, 1.97, 1.98, 1.985, 1.99, 2.05, 2.1]
corner = (Align.MIN, Align.MIN, Align.MIN)
# Around the middle of the long spline edge that continues the spline at a blocked corner
# tangentially, clear of the corners; the second box is the first one turned by 180° about X.
BOXES = [
    Pos(3, 0, -26) * Box(11, 14, 16, align=corner),
    Pos(3, -14, 10) * Box(11, 14, 16, align=corner),
]


def volume(shape):
    props = GProp_GProps()
    BRepGProp.VolumePropertiesGK_s(shape.wrapped, props, 1e-9, False, True, False, False, False)
    return props.Mass()


def hook():
    tube = extrude(Plane.XZ * (Circle(25) - Circle(20)), 50, both=True)
    outline = Polygon((0, -51), (40, -51), (40, 10), (0, 10), align=None)
    corner = [v for v in outline.vertices() if abs(v.X) < 1e-9 and abs(v.Y - 10) < 1e-9]
    plan = Pos(0, 0, -40) * extrude(fillet(corner, 20), 80)
    wedge = extrude(Plane.XZ * Polygon((0, 0), (0, -40), (69.282, -40), align=None), 60, both=True)
    lower = plan & wedge
    upper = lower.rotate(Axis.X, 180)
    return tube - (lower + (plan & plan.rotate(Axis.X, 180)) + upper)


def is_sharp(shape, e):
    faces = [f for f in shape.faces() if any(e.is_same(x) for x in f.edges())]
    if len(faces) != 2:
        return False
    p = e.position_at(0.5)
    return (faces[0].normal_at(p) - faces[1].normal_at(p)).length > 1e-4


def rounded(r):
    body = hook()
    edges = [
        e
        for e in body.edges()
        if abs(e.center().Y) <= 49.9 and e.center().X >= 10 - 1e-9 and is_sharp(body, e)
    ]
    try:
        s = fillet(edges, r)
        tol = ShapeAnalysis_ShapeTolerance().Tolerance(s.wrapped, 1)
        boxes = [volume(s & b) for b in BOXES]
        return r, len(edges), volume(body), volume(s), s.is_valid, tol, boxes
    except Exception as e:  # noqa: BLE001 - OCCT cannot build this radius
        return r, len(edges), volume(body), None, False, str(e)[:60], None


def lagrange(points, x):
    total = 0.0
    for i, (xi, yi) in enumerate(points):
        w = yi
        for j, (xj, _) in enumerate(points):
            if i != j:
                w *= (x - xj) / (xi - xj)
        total += w
    return total


if __name__ == "__main__":
    good = []
    parts = [[], []]
    with ProcessPoolExecutor(4) as pool:
        for r, n, v0, v, valid, tol, boxes in pool.map(rounded, RADII + [2.0]):
            print(r, "edges", n, "body", v0, "volume", v, "valid", valid, "tolerance", tol, boxes)
            if v is not None and valid and tol <= 1e-3 and r != 2.0:
                good.append((r, v))
                for part, b in zip(parts, boxes):
                    part.append((r, b))
    for part in parts:
        subsets = [lagrange(c, 2.0) for c in combinations(part, len(part) - 2)]
        print("R2 in a box:", lagrange(part, 2.0), "subsets", min(subsets), "to", max(subsets))
    print("R2 from all points:", lagrange(good, 2.0))
    subsets = [lagrange(c, 2.0) for c in combinations(good, max(3, len(good) - 2))]
    print("R2 from subsets:", min(subsets), "to", max(subsets))
