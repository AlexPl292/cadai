from build123d import *

# Plate with a boss and a sloped rib. The rib top gets a near-full round (1.999 on a
# 4-wide rib), then its remaining edges a fillet 2. One blend face of the second fillet
# is a B-spline whose area integrand is noisy at the 1e-12 level (T067).
base = Box(60, 30, 5, align=Align.MIN)
rib = extrude(
    Plane.XZ * Polygon((5, 5), (56, 22), (56, 5), align=None), amount=2, both=True
).moved(Location((0, 15, 0)))
boss = Pos(60, 15, 5) * Cylinder(10, 20, align=(Align.CENTER, Align.CENTER, Align.MIN))
b = base + rib + boss

top = [e for e in b.edges() if e.geom_type == GeomType.LINE and e.length > 40 and e.center().Z > 6]
assert len(top) == 2, len(top)
rt = fillet(top, 1.999)

# The rib faces left after the first fillet: two sides and the thin top sliver.
rounds = [f for f in rt.faces() if f.geom_type == GeomType.CYLINDER and f.radius < 2.5]
rib_faces = [
    f
    for f in rt.faces()
    if f.geom_type == GeomType.PLANE
    and (abs(f.center().Y - 13) < 1e-6 or abs(f.center().Y - 17) < 1e-6 or f.area < 1)
]
assert len(rounds) == 2 and len(rib_faces) == 3, (len(rounds), len(rib_faces))
skip = [e for f in rounds for e in f.edges()]
edges = []
for f in rib_faces:
    for e in f.edges():
        if not any(e.is_same(x) for x in skip) and not any(e.is_same(x) for x in edges):
            edges.append(e)
result = fillet(edges, 2)
