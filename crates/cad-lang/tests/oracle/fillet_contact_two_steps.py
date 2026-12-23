# T248 oracle: the drafted arm of `fillet_contact_two_steps.rs` (`r`), rounded R2 on every
# sharp edge except the edges of its -Z faces: the convex edges first, then the edges of that
# result that are concave.
# Input: cadai's STEP export of `r` (`cad export arm.cad r.step --part r`, re-read and
# compared by cadai), passed in the env var STEP. build123d classifies the edges itself:
# - smooth (the two face normals at the edge midpoint agree within 1e-3; the
#   rib's tangent_arc ends are 3.5e-5 off, every sharp edge is over 1e-2) or seam: skipped;
# - convex: the point m + e·n1 − e·n2 (m the midpoint, n1/n2 the outward face normals there,
#   e = 1e-3) is outside the solid; concave: inside.
# Run: cd oracle && STEP=<r.step> uv run measure.py \
#   ../crates/cad-lang/tests/oracle/fillet_contact_two_steps.py
import os

from build123d import Axis, GeomType, Vector, fillet, import_step
from OCP.BRepClass3d import BRepClass3d_SolidClassifier
from OCP.TopAbs import TopAbs_IN, TopAbs_OUT

R = 2.0
E = 1e-3

shape = import_step(os.environ["STEP"])
solids = shape.solids()
assert len(solids) == 1, len(solids)
r = solids[0]
print("r", r.volume)


def kind(solid, edge):
    faces = [f for f in solid.faces() if any(edge.is_same(x) for x in f.edges())]
    if len(faces) != 2:
        return "seam"
    m = edge @ 0.5
    n1, n2 = (f.normal_at(m) for f in faces)
    if (n1 - n2).length < 1e-3:
        return "smooth"
    p = m + n1 * E - n2 * E
    c = BRepClass3d_SolidClassifier(solid.wrapped, p.to_pnt(), 1e-7)
    state = c.State()
    assert state in (TopAbs_IN, TopAbs_OUT), (m, state)
    return "convex" if state == TopAbs_OUT else "concave"


def down(face):
    return face.geom_type == GeomType.PLANE and (face.normal_at() - Vector(0, 0, -1)).length < 1e-9


bottom = [e for f in r.faces() if down(f) for e in f.edges()]
kinds = [(e, kind(r, e)) for e in r.edges() if not any(e.is_same(b) for b in bottom)]
convex = [e for e, k in kinds if k == "convex"]
concave = [e for e, k in kinds if k == "concave"]
print("convex", len(convex), "concave", len(concave), "other", len(kinds) - len(convex) - len(concave))
a = fillet(convex, R)
print("a", a.volume)
# The concave edges of the first round's result (all of them are selected: the -Z faces
# have no concave edge, checked here).
assert not any(kind(r, e) == "concave" for e in bottom)
again = [e for e in a.edges() if kind(a, e) == "concave"]
print("again", len(again))
result = fillet(again, R)
