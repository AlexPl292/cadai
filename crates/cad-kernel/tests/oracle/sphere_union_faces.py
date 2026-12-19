# build123d #1354: loft through the faces of two fused spheres hangs in OCCT.
# Writes each face of the fused shape to its own STEP file. Checked with
# `timeout 30 python -c "from build123d import *; a = Sphere(1); a += Pos(1,1,1) * Sphere(1); loft(a)"`:
# exit 124 (killed after 30 s) with build123d 0.14.0 / OCP (oracle venv).
from build123d import *

a = Sphere(1) + Pos(1, 1, 1) * Sphere(1)
faces = a.faces()
assert len(faces) == 2, len(faces)
for i, f in enumerate(faces, 1):
    export_step(f, f"sphere_union_face_{i}.step")
