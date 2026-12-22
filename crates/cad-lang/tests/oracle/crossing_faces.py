# T226 oracle: does a STEP solid cross itself? Two tests that do not use OCCT's
# self-interference check:
# - fold: every spline face is sampled on a 200 x 200 grid of its parameters; the normal
#   dS/du x dS/dv must stay within 90 degrees of the face's mean normal inside the trimmed
#   face. Then the face is a graph over one plane and cannot cross itself.
# - triangles: the solid is triangulated (chord 0.002, angle 0.1); two triangles without a
#   common corner must not cross. Crossing depth below 0.005 (chord error of both) is noise.
# It also prints what BOPAlgo_ArgumentAnalyzer reports.
# Run: cd oracle && uv run python ../crates/cad-lang/tests/oracle/crossing_faces.py part.step
import sys

import numpy as np
from build123d import Face, GeomType, import_step
from OCP.BOPAlgo import BOPAlgo_ArgumentAnalyzer
from OCP.BRep import BRep_Tool
from OCP.BRepClass import BRepClass_FaceExplorer, BRepClass_FaceClassifier
from OCP.BRepMesh import BRepMesh_IncrementalMesh
from OCP.BRepTools import BRepTools
from OCP.gp import gp_Pnt, gp_Pnt2d, gp_Vec
from OCP.TopAbs import TopAbs_IN
from OCP.TopLoc import TopLoc_Location

CHORD, NOISE = 0.002, 0.005


def fold(face, n=200):
    """Smallest cosine between a normal in the face and the face's mean normal."""
    surface = BRep_Tool.Surface_s(face.wrapped)
    u0, u1, v0, v1 = BRepTools.UVBounds_s(face.wrapped)
    normals = []
    p, du, dv = gp_Pnt(), gp_Vec(), gp_Vec()
    for i in range(n):
        for j in range(n):
            u, v = u0 + (u1 - u0) * (i + 0.5) / n, v0 + (v1 - v0) * (j + 0.5) / n
            where = BRepClass_FaceClassifier(BRepClass_FaceExplorer(face.wrapped), gp_Pnt2d(u, v), 1e-9)
            if where.State() != TopAbs_IN:
                continue
            surface.D1(u, v, p, du, dv)
            w = du.Crossed(dv)
            if w.Magnitude() > 1e-14:
                normals.append([w.X() / w.Magnitude(), w.Y() / w.Magnitude(), w.Z() / w.Magnitude()])
    normals = np.array(normals)
    mean = normals.mean(axis=0)
    return float((normals @ (mean / np.linalg.norm(mean))).min()), len(normals)


def triangles(solid):
    BRepMesh_IncrementalMesh(solid.wrapped, CHORD, False, 0.1, True)
    out, owner = [], []
    for k, face in enumerate(solid.faces()):
        loc = TopLoc_Location()
        mesh = BRep_Tool.Triangulation_s(face.wrapped, loc)
        move = loc.Transformation()
        points = [mesh.Node(i).Transformed(move) for i in range(1, mesh.NbNodes() + 1)]
        points = np.array([[q.X(), q.Y(), q.Z()] for q in points])
        for i in range(1, mesh.NbTriangles() + 1):
            a, b, c = mesh.Triangle(i).Get()
            out.append(points[[a - 1, b - 1, c - 1]])
            owner.append(k)
    return np.array(out), np.array(owner)


def pierce(edges_a, edges_b, tri):
    """Depth by which segments a-b go through triangles: 0 when they miss."""
    e1, e2 = tri[:, 1] - tri[:, 0], tri[:, 2] - tri[:, 0]
    normal = np.cross(e1, e2)
    size = np.linalg.norm(normal, axis=1)
    ok = size > 1e-12
    normal = normal / np.where(ok, size, 1)[:, None]
    da = np.einsum("ij,ij->i", edges_a - tri[:, 0], normal)
    db = np.einsum("ij,ij->i", edges_b - tri[:, 0], normal)
    ok &= da * db < 0
    t = da / np.where(ok, da - db, 1)
    hit = edges_a + t[:, None] * (edges_b - edges_a)
    for i in range(3):
        side = np.cross(tri[:, (i + 1) % 3] - tri[:, i], hit - tri[:, i])
        ok &= np.einsum("ij,ij->i", side, normal) > 0
    return np.where(ok, np.minimum(abs(da), abs(db)), 0)


def crossings(solid):
    tris, owner = triangles(solid)
    low, high = tris.min(axis=1), tris.max(axis=1)
    order = np.argsort(low[:, 0])
    tris, owner, low, high = tris[order], owner[order], low[order], high[order]
    worst, pairs = 0.0, {}
    for i in range(len(tris)):
        end = np.searchsorted(low[:, 0], high[i, 0], side="right")
        j = np.arange(i + 1, end)
        j = j[(low[j, 1:] <= high[i, 1:]).all(axis=1) & (high[j, 1:] >= low[i, 1:]).all(axis=1)]
        if not len(j):
            continue
        gaps = np.linalg.norm(tris[j][:, :, None] - tris[i][None, None], axis=3)
        j = j[gaps.min(axis=(1, 2)) > 1e-7]
        if not len(j):
            continue
        one = np.broadcast_to(tris[i], (len(j), 3, 3))
        depth = np.zeros(len(j))
        for k in range(3):
            depth = np.maximum(depth, pierce(one[:, k], one[:, (k + 1) % 3], tris[j]))
            depth = np.maximum(depth, pierce(tris[j][:, k], tris[j][:, (k + 1) % 3], one))
        worst = max(worst, float(depth.max()))
        for m in np.flatnonzero(depth > NOISE):
            key = tuple(sorted((int(owner[i]), int(owner[j[m]]))))
            pairs[key] = max(pairs.get(key, 0.0), float(depth[m]))
    return len(tris), worst, pairs


if __name__ == "__main__":
    solid = import_step(sys.argv[1]).solids()[0]
    check = BOPAlgo_ArgumentAnalyzer()
    check.SetShape1(solid.wrapped)
    check.SelfInterMode = True
    check.Perform()
    for r in check.GetCheckResult():
        print("BOPAlgo:", r.GetCheckStatus().name, "between", r.GetFaultyShapes1().Extent(), "shapes")
    for face in solid.faces():
        if face.geom_type == GeomType.BSPLINE:
            c = face.center()
            print("spline face area %.4f at (%.3f, %.3f, %.3f): smallest cosine %.4f, %d samples"
                  % (face.area, c.X, c.Y, c.Z, *fold(face)))
    print("triangles %d, deepest crossing %.2e, crossing faces %s" % crossings(solid))
