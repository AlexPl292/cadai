# T203 oracle. Union of two parts that cadai exported to STEP, each of which passes cadai's
# STEP round-trip check: `smoothed` (the extruded outline with the spline fillet) and `cap`
# (sphere R35 cut by a box) of the reproducer in `tests/sphere_cap_union.rs`.
# Export the parts: write the reproducer with `result = smoothed` and with `result = cap`,
# then `cad export smoothed.cad <dir>/smoothed.step` and `cad export cap.cad <dir>/cap.step`.
# Run: cd oracle && T203_DIR=<dir> uv run measure.py \
#   ../crates/cad-lang/tests/oracle/sphere_cap_union.py
import os

from build123d import import_step

d = os.environ["T203_DIR"]
result = import_step(f"{d}/smoothed.step") + import_step(f"{d}/cap.step")
