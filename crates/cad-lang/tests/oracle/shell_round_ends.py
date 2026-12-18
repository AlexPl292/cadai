# T111 oracle, way out W: the 3 shell (open at the bottom and the back) of the cover in
# `shell_round_ends.rs` (`WAY_OUT` without its last line). build123d cannot build that part:
# the R8 fillet of the 4 corner edges fails in the oracle's OCCT (OCP 8.0.1), so the shell is
# measured on cadai's STEP export of the part before the shell.
# Run:
#   head -n -1 W.cad > w.cad   (W = the WAY_OUT program; the last line is the shell)
#   cad export w.cad /tmp/t111_w.step
#   cd oracle && STEP=/tmp/t111_w.step uv run measure.py ../crates/cad-lang/tests/oracle/shell_round_ends.py
import os

from build123d import Axis, import_step, offset

part = import_step(os.environ.get("STEP", "/tmp/t111_w.step"))
opens = [part.faces().sort_by(Axis.Z)[0], part.faces().sort_by(Axis.Y)[-1]]
assert opens[0].center().Z < 1e-9 and abs(opens[1].center().Y) < 1e-9, opens
result = offset(part, amount=-3, openings=opens)
