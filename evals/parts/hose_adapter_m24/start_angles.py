# The face-type counts of the M24x2 hose adapter over the thread start angle (T171).
# The prompt leaves the start angle free. The planes z = 0 and z = 12 and the seam of the d24
# body cylinder cut the helical crest band at places that depend on that angle, so the number
# of crest (and root) pieces changes; volume, area and bbox do not.
#
# Usage (from oracle/): uv run ../evals/parts/hose_adapter_m24/start_angles.py [step_deg]
# Prints {"step_deg", "accepted": [{"face_types", "angles"}]} as JSON: every distinct
# face-type count map of `oracle.py`'s `adapter(start)` for start = 0, step, 2*step, ... < 360,
# with the start angles (degrees) that give it. start_angles.json is this output for step 1.
import json
import runpy
import sys
from collections import Counter
from pathlib import Path

HERE = Path(__file__).resolve().parent
adapter = runpy.run_path(str(HERE / "oracle.py"))["adapter"]

step = float(sys.argv[1]) if len(sys.argv) > 1 else 1.0
reference = adapter(0.0).volume


def build(start):
    """The first construction that OCCT builds right at `start`, or None. A right build is one
    valid solid of the reference volume: build123d's fixed-order volume scatters ~1e-6 over the
    angles, a dropped tooth or a broken groove is >= 6e-4."""
    for trim in (True, False):
        part = adapter(start, trim)
        if part.is_valid and len(part.solids()) == 1 and abs(part.volume / reference - 1) < 1e-5:
            return part
    return None


found = {}
failed = []
start = 0.0
while start < 360.0:
    part = build(start)
    if part is None:
        failed.append(start)
        print(f"start {start}: no right build", file=sys.stderr)
    else:
        counts = Counter(f.geom_type.name for f in part.faces())
        key = json.dumps(dict(sorted(counts.items())))
        found.setdefault(key, []).append(start)
        print(f"start {start}: {key}", file=sys.stderr)
    start += step

accepted = [{"face_types": json.loads(k), "angles": a} for k, a in sorted(found.items())]
print(json.dumps({"step_deg": step, "accepted": accepted, "failed": failed}, indent=1))
