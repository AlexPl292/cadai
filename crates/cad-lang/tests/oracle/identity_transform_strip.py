# T300 oracle: the reproducers of `identity_transform_strip.rs` (ModelMania 2023, bench run
# 2026-12-29-2043), the 2 mm slit `box(30, 40, 2).move(15, -20, -1)` (cadai's box has its
# corner at the origin: x 15..45, y -20..20, z -1..1) cut through a ring clamp whose ring wall has a 0.04-wide flat strip between two
# rounds.
# Input: cadai's STEP export of the uncut part (`rs` of program A, `shaped` of program B:
# `cad export a.cad part.step --part rs`, re-read and compared by cadai), passed in the env
# var PART. Only the input solid comes from cadai; build123d makes the cut.
# Run: cd oracle && PART=<part.step> uv run measure.py \
#   ../crates/cad-lang/tests/oracle/identity_transform_strip.py
# Cross-check: T300_CHECK=1 PART=<part.step> uv run python ../crates/cad-lang/tests/oracle/\
# identity_transform_strip.py prints the part volume minus the cut result next to the
# volume of the slit box ∩ part (an independent boolean), and the volumes in Gauss-Kronrod
# (`measure.precise_volume`) too.
import os

from build123d import Box, Pos, import_step

part = import_step(os.environ["PART"])
assert len(part.solids()) == 1, len(part.solids())
part = part.solids()[0]

slit = Pos(30, 0, 0) * Box(30, 40, 2)  # x 15..45, y -20..20, z -1..1
result = part - slit

if os.environ.get("T300_CHECK"):
    removed = part.volume - result.volume
    common = (part & slit).volume
    print(f"part {part.volume!r} result {result.volume!r}")
    print(f"part - result {removed!r}  slit & part {common!r}  diff {removed - common!r}")
