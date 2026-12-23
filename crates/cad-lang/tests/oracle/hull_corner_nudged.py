# T243 oracle: the R1.5 corner rounds of reproducer R (`hull_junction_nudge.rs`) with the hull
# circles of `plan` 0.001 smaller (the narrowing the error hint names). build123d's fillet of
# the same 4 edges, measured on cadai's STEP of `body` (the part before the corner rounds);
# the material the rounds add is V(result) - V(base).
# Run:
#   cad export n.cad /tmp/t243_body.step --part body   (n.cad = NUDGED of the test)
#   cd oracle && STEP=/tmp/t243_body.step uv run measure.py ../crates/cad-lang/tests/oracle/hull_corner_nudged.py
import os
import sys

from build123d import GeomType, fillet, import_step

base = import_step(os.environ.get("STEP", "/tmp/t243_body.step"))
# The vertical pocket corners at the bosses: lines along Z, 7.5 long, z 3..10.5.
corners = [
    e
    for e in base.edges()
    if e.geom_type == GeomType.LINE
    and abs(e.length - 7.5) < 1e-6
    and abs(abs((e @ 1 - e @ 0).normalized().Z) - 1) < 1e-9
]
assert len(corners) == 4, corners
result = fillet(corners, 1.5)
print(f"base {base.volume!r} result {result.volume!r}", file=sys.stderr)
