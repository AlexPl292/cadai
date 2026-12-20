"""Read a 3MF file with lib3mf (the 3MF Consortium's reference implementation), print JSON.

Usage: uv run read_3mf.py <file.3mf>

Output keys: unit (lib3mf unit name), build_items, objects: a list with per mesh object
vertices, triangles, manifold (lib3mf IsManifoldAndOriented), volume (divergence theorem
over the triangles), bbox {min, max}. A file lib3mf rejects exits 1 with its message.
"""

import json
import sys

import lib3mf

UNITS = {
    lib3mf.ModelUnit.MicroMeter: "micron",
    lib3mf.ModelUnit.MilliMeter: "millimeter",
    lib3mf.ModelUnit.CentiMeter: "centimeter",
    lib3mf.ModelUnit.Inch: "inch",
    lib3mf.ModelUnit.Foot: "foot",
    lib3mf.ModelUnit.Meter: "meter",
}


def mesh_info(mesh) -> dict:
    points = [tuple(v.Coordinates) for v in mesh.GetVertices()]
    triangles = [tuple(t.Indices) for t in mesh.GetTriangleIndices()]
    volume = 0.0
    for i, j, k in triangles:
        a, b, c = points[i], points[j], points[k]
        volume += (
            a[0] * (b[1] * c[2] - b[2] * c[1])
            + a[1] * (b[2] * c[0] - b[0] * c[2])
            + a[2] * (b[0] * c[1] - b[1] * c[0])
        ) / 6.0
    lo = [min(p[i] for p in points) for i in range(3)]
    hi = [max(p[i] for p in points) for i in range(3)]
    return {
        "vertices": len(points),
        "triangles": len(triangles),
        "manifold": bool(mesh.IsManifoldAndOriented()),
        "volume": volume,
        "bbox": {"min": lo, "max": hi},
    }


def read(path: str) -> dict:
    wrapper = lib3mf.get_wrapper()
    model = wrapper.CreateModel()
    model.QueryReader("3mf").ReadFromFile(path)
    objects = []
    it = model.GetMeshObjects()
    while it.MoveNext():
        objects.append(mesh_info(it.GetCurrentMeshObject()))
    items = model.GetBuildItems()
    count = 0
    while items.MoveNext():
        count += 1
    return {"unit": UNITS[model.GetUnit()], "build_items": count, "objects": objects}


def main() -> int:
    if len(sys.argv) != 2:
        print("usage: read_3mf.py <file.3mf>", file=sys.stderr)
        return 2
    try:
        out = read(sys.argv[1])
    except lib3mf.ELib3MFException as e:
        print(f"lib3mf cannot read {sys.argv[1]}: {e}", file=sys.stderr)
        return 1
    print(json.dumps(out))
    return 0


if __name__ == "__main__":
    sys.exit(main())
