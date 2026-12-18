# T111 oracle: the cover of `shell_round_ends.rs` without rounds (`PART`, result `base`),
# shelled 3 open at the bottom and the back. build123d builds this base (drafts and sphere
# cuts) with the same volume as cadai, 192237.0277 (build123d 192237.02770513762), but its
# `offset` fails on the build123d base; it works on cadai's STEP of the base, so the shell is
# measured there.
# Run:
#   cad export base.cad /tmp/t111_base.step   (base.cad = PART of shell_round_ends.rs)
#   cd oracle && STEP=/tmp/t111_base.step uv run measure.py ../crates/cad-lang/tests/oracle/shell_cover_base.py
import os

from build123d import Axis, import_step, offset

base = import_step(os.environ.get("STEP", "/tmp/t111_base.step"))
opens = [base.faces().sort_by(Axis.Z)[0], base.faces().sort_by(Axis.Y)[-1]]
assert abs(opens[0].center().Z) < 1e-9 and abs(opens[1].center().Y) < 1e-9, opens
result = offset(base, amount=-3, openings=opens)
