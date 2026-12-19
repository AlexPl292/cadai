"""T154: the snap-fit box and lid oracles fit together in their assembled position.

The design states 0.2 clearance on every lid-to-box side (lip to cavity wall, bead to groove)
and the lid plate resting on the box rim. Expected values are from the design, not measured.
"""

import runpy
from pathlib import Path

import pytest
from build123d import Pos

PARTS = Path(__file__).resolve().parents[2] / "evals" / "parts"


def part(name: str):
    return runpy.run_path(str(PARTS / name / "oracle.py"))["result"]


BOX = part("snapfit_box")
LID = part("snapfit_lid")


def overlap(lid) -> float:
    common = BOX & lid
    return sum(s.volume for s in common.solids())


def test_assembled_parts_do_not_overlap():
    assert overlap(LID) == pytest.approx(0.0, abs=1e-9)


@pytest.mark.parametrize("axis", [(1, 0, 0), (-1, 0, 0), (0, 1, 0), (0, -1, 0)])
def test_lid_has_0_2_clearance_sideways(axis):
    # A shift just under the clearance keeps the parts apart; just over it, the lip or a bead
    # enters the box wall.
    for shift, apart in [(0.19, True), (0.21, False)]:
        moved = Pos(*(shift * a for a in axis)) * LID
        assert (overlap(moved) < 1e-9) == apart, (axis, shift)


def test_lid_plate_rests_on_the_rim():
    # The plate bottom (z = 25) touches the rim top: any drop makes them overlap.
    assert overlap(Pos(0, 0, -0.01) * LID) > 0


def test_box_bbox_matches_the_blog():
    # ModelRift's snap-fit box reports a 54.8 x 30.8 x 25.0 mm bounding box.
    size = BOX.bounding_box().size
    assert (size.X, size.Y, size.Z) == pytest.approx((54.8, 30.8, 25.0), abs=1e-9)
