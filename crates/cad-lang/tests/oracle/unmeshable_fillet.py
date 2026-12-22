# T211 oracle. A drafted plate with R8 corners stands on a lug whose edge at x = 10 (B: a
# neck of that width) ends exactly 2 from the corner arc. The bottom edges get a round. At R2
# OCCT makes two cylinder faces of zero width that cannot be triangulated; at
# R2 * (1 - 1e-4) = 1.9998 every face triangulates.
#   CASE=A: plate 60 x 30, lug a box 20 x 40 x 20; all edges at z = -5.
#   CASE=B: plate with a round end R15, lug a drafted eye; the edges at z = -5 up to x = 12.
# The body is built from build123d primitives and build123d's own `draft`; nothing comes from
# cadai. The script fails when a face of the result has no triangulation.
# Run: cd oracle && CASE=A R=1.9998 uv run measure.py \
#   ../crates/cad-lang/tests/oracle/unmeshable_fillet.py
import os

from build123d import (
    Align,
    Axis,
    Box,
    Circle,
    Cylinder,
    GeomType,
    Plane,
    Pos,
    Rot,
    draft,
    fillet,
)
from OCP.BRep import BRep_Tool
from OCP.BRepMesh import BRepMesh_IncrementalMesh
from OCP.TopLoc import TopLoc_Location

case = os.environ["CASE"]
radius = float(os.environ["R"])
CORNER = (Align.MIN, Align.MIN, Align.MIN)


def side_faces(part):
    """The walls along Z: planes with a horizontal normal, and cylinders about Z."""
    return [
        f
        for f in part.faces()
        if f.geom_type == GeomType.CYLINDER or abs(f.normal_at().Z) < 1e-6
    ]


def at_x(part, x):
    return [
        e
        for e in part.edges().filter_by(Axis.Z)
        if abs(e.center().X - x) < 1e-6
    ]


plate = Pos(0, 0, -5) * Box(60, 30, 5, align=CORNER)
if case == "A":
    plate = fillet(plate.edges().filter_by(Axis.Z), 8)
    plate = draft(side_faces(plate), Plane.XY, 5)
    lug = Pos(10, -5, -25) * Box(20, 40, 20, align=CORNER)
else:
    plate = fillet(at_x(plate, 0), 8)
    plate = plate + Pos(60, 15, -2.5) * Cylinder(15, 5)
    plate = draft(side_faces(plate), Plane.XY, 5)
    # The eye: a cylinder R10 about the line x = 20, z = -10 and the block above it, 30 wide.
    lug = Pos(20, 15, -10) * Rot(90, 0, 0) * Cylinder(10, 30)
    lug = lug + Pos(10, 0, -10) * Box(20, 30, 8, align=CORNER)
    ends = [f for f in lug.faces() if f.geom_type == GeomType.PLANE and abs(f.normal_at().Y) > 0.999]
    assert len(ends) == 2, len(ends)
    lug = draft(ends, Plane.XY, 5)
body = plate + lug


def picked(edge):
    box = edge.bounding_box()
    if case == "A":
        return box.max.Z <= -4.5 and box.min.Z >= -5.5
    return box.max.Z <= -4.5 and box.max.X <= 12


edges = [e for e in body.edges() if picked(e)]
print("body volume", body.volume, "edges", len(edges))
result = fillet(edges, radius)

BRepMesh_IncrementalMesh(result.wrapped, 0.08, False, 0.3, False)
bad = [
    f
    for f in result.faces()
    if BRep_Tool.Triangulation_s(f.wrapped, TopLoc_Location()) is None
]
for f in bad:
    print("no triangulation:", f.geom_type, "area", f.area, "edges", [e.length for e in f.edges()])
assert not bad, f"{len(bad)} faces cannot be triangulated"
