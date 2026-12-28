# T295 oracle: fixture H of `fillet_open_face_group.rs` (`hooks`, a slot body with a Ø40 hole
# and hook cuts at x = 50..90), every edge the hook cuts made rounded R2 in two steps: first
# the selected edges on the y = 0 face, then the edges of that result that lie on the other
# selected edges.
# Input: cadai's STEP exports of `hooks` and `hook_tool` (`cad export h.cad hooks.step --part
# hooks`, `... tool.step --part hook_tool`, each re-read and compared by cadai), passed in the
# env vars HOOKS and TOOL. Only the input solids come from cadai; build123d selects the edges
# and builds both fillets itself:
# - selected: the edges of `hooks` whose midpoint lies on a face of `hook_tool` (the edges
#   `created_by=hook_tool`), less the smooth ones (the two face normals at the midpoint agree
#   within 1e-3: seams between coplanar faces of two touching tool solids, which no fillet
#   rounds): 22;
# - first step: the selected edges with both ends at y = 0: 2;
# - second step: the edges of the first result whose ends both lie on one of the other 20
#   selected edges and that have its curve type: 20.
# Run: cd oracle && HOOKS=<hooks.step> TOOL=<tool.step> uv run measure.py \
#   ../crates/cad-lang/tests/oracle/hook_fillet_two_steps.py
import os

from build123d import Vertex, fillet, import_step

R = 2.0
TOL = 1e-5

hooks = import_step(os.environ["HOOKS"])
assert len(hooks.solids()) == 1, len(hooks.solids())
hooks = hooks.solids()[0]
tool = import_step(os.environ["TOOL"])
tool_faces = tool.faces()


def near(p, shape):
    return Vertex(p.X, p.Y, p.Z).distance_to(shape) <= TOL


def smooth(edge):
    faces = [f for f in hooks.faces() if any(edge.is_same(x) for x in f.edges())]
    assert len(faces) == 2, len(faces)
    m = edge @ 0.5
    n1, n2 = (f.normal_at(m) for f in faces)
    return (n1 - n2).length < 1e-3


selected = [
    e for e in hooks.edges() if any(near(e @ 0.5, f) for f in tool_faces) and not smooth(e)
]
assert len(selected) == 22, len(selected)
first = [e for e in selected if abs((e @ 0).Y) <= TOL and abs((e @ 1).Y) <= TOL]
assert len(first) == 2, first
rest = [e for e in selected if not any(e.is_same(f) for f in first)]
assert len(rest) == 20, len(rest)

a = fillet(first, R)
print("first step", a.volume)
again = [
    n
    for n in a.edges()
    if any(
        n.geom_type == o.geom_type and near(n @ 0, o) and near(n @ 1, o) and near(n @ 0.5, o)
        for o in rest
    )
]
assert len(again) == 20, len(again)
# OCP's fillet builder depends on the order of its edges here: 6 of 12 orders tried fail on
# the corner at (50, 100, 22.5); the 6 that work agree in volume to 3.2e-7 relative
# (554227.134..554227.315). The edges go in sorted by midpoint (y, x, z).
again.sort(key=lambda e: tuple(round(v, 6) for v in ((e @ 0.5).Y, (e @ 0.5).X, (e @ 0.5).Z)))
result = fillet(again, R)
assert result.is_valid
