"""Oracle for T279 (`fillet_cause_groups.rs`): OCCT's faulty contours of the R2 fillet on the
reproducer body, measured with OCP (oracle venv) on cadai's STEP export of

    body = box(48, 22, 51).move(-24, -11, 0)
    boss = cylinder(13, 16).move(0, 0, 51)
    step = box(20, 22, 3).move(4, -11, 0)
    p = body + boss - step

(`cad export p.cad p.step`). Run: `oracle/.venv/bin/python fillet_cause_groups.py p.step`.

For each selection it prints whether `BRepFilletAPI_MakeFillet` is done (and the result
valid), and the midpoints of the edges of the faulty contours with their status.
"""

import subprocess
import sys

from build123d import import_step
from OCP.BRepAdaptor import BRepAdaptor_Curve
from OCP.BRepCheck import BRepCheck_Analyzer
from OCP.BRepFilletAPI import BRepFilletAPI_MakeFillet


def mid(e):
    c = BRepAdaptor_Curve(e)
    p = c.Value((c.FirstParameter() + c.LastParameter()) / 2)
    return (round(p.X(), 4), round(p.Y(), 4), round(p.Z(), 4))


def near(p, q):
    return all(abs(a - b) < 0.05 for a, b in zip(p, q))


def run(shape, edges, leave_out, label):
    mk = BRepFilletAPI_MakeFillet(shape)
    n = 0
    for e in edges:
        if any(near(mid(e), q) for q in leave_out):
            continue
        mk.Add(2.0, e)
        n += 1
    try:
        mk.Build()
    except Exception as ex:  # noqa: BLE001
        print(label, n, "edges: exception", ex)
    done = mk.IsDone()
    valid = done and BRepCheck_Analyzer(mk.Shape()).IsValid()
    print(label, n, "edges: done", done, "valid", valid, "faulty", mk.NbFaultyContours())
    for i in range(1, mk.NbFaultyContours() + 1):
        ic = mk.FaultyContour(i)
        status = mk.StripeStatus(ic)
        for j in range(1, mk.NbEdges(ic) + 1):
            print("  ", status, mid(mk.Edge(ic, j)))


def main():
    part = import_step(sys.argv[1])
    shape = part.wrapped
    edges = [e.wrapped for e in part.edges()]
    # Every edge but the boss top circle (the `>Z` edges, z = 67).
    edges = [e for e in edges if mid(e)[2] < 66.9]
    pair = [(4, 0, 0)]
    # Parameter midpoints: the arcs at (0, ±13, 51) (their centroids are at ±12.3262).
    top = [(0, -11, 51), (0, 11, 51), (0, -13, 51), (0, 13, 51)]
    cases = {
        "all": [],
        "without (4, 0, 0)": pair,
        "without (4, 0, 0) and z = 51": pair + top,
    }
    if len(sys.argv) > 2:
        label = sys.argv[2]
        run(shape, edges, cases[label], label)
        return
    # One process per case: OCP's OCCT crashes (SIGBUS) on the last selection, which
    # cadai's OCCT fillets to a valid solid; that check asserts validity only.
    for label in cases:
        out = subprocess.run([sys.executable, "-I", __file__, sys.argv[1], label])
        if out.returncode != 0:
            print(label, ": OCP crashed, exit", out.returncode)


main()
