# T226 oracle: the T096 web and boss (`shallow_junction_body.py`, T095_RB=24) with R4 on the
# concave boss junction, then a second round on the other sharp edges.
# build123d builds the second round at exactly R4: a valid solid with no face that crosses
# another (OCP BRepAlgoAPI_Check). The volume is Gauss-Kronrod with two eps.
# Run: cd oracle && uv run python ../crates/cad-lang/tests/oracle/sliver_second_fillet.py
import os
import runpy
from concurrent.futures import ProcessPoolExecutor
from pathlib import Path

from build123d import GeomType, Vertex, fillet
from OCP.BRepAlgoAPI import BRepAlgoAPI_Check
from OCP.BRepGProp import BRepGProp
from OCP.GProp import GProp_GProps
from OCP.ShapeAnalysis import ShapeAnalysis_ShapeTolerance

RADII = [3.99, 3.9996, 4.0, 4.01]


def volume(shape, eps):
    props = GProp_GProps()
    BRepGProp.VolumePropertiesGK_s(shape.wrapped, props, eps, False, True, False, False, False)
    return props.Mass()


def second_round(radius):
    os.environ["T095_RB"] = "24"
    body = runpy.run_path(str(Path(__file__).with_name("shallow_junction_body.py")))["result"]
    seams, junction, others = [], [], []
    for edge in body.edges():
        c = edge.center()
        from_axis = ((c.X - 120) ** 2 + (c.Z - 100) ** 2) ** 0.5
        if edge.geom_type == GeomType.LINE and abs(edge.length - 50) < 1e-6:
            seams.append(edge)
        elif from_axis < 25 + 1e-6 and abs(c.Y) < 10 + 1e-6:
            junction.append(edge)
        else:
            others.append(edge)
    first = fillet(junction, 4)
    # The edges of the first result that lie on the other edges of the body.
    picked = [
        e
        for e in first.edges()
        if e.length > 1e-6
        and any(o.distance_to(Vertex(*e.position_at(0.5))) < 1e-5 for o in others)
    ]
    solid = fillet(picked, radius)
    return (
        radius,
        len(junction),
        len(picked),
        solid.is_valid,
        BRepAlgoAPI_Check(solid.wrapped, False, True).IsValid(),
        ShapeAnalysis_ShapeTolerance().Tolerance(solid.wrapped, 1),
        volume(solid, 1e-7),
        volume(solid, 1e-9),
    )


if __name__ == "__main__":
    with ProcessPoolExecutor(len(RADII)) as pool:
        for row in pool.map(second_round, RADII):
            print("R%s junction %d picked %d valid %s no-crossing %s tol %.2e volume %.4f %.4f" % row)
