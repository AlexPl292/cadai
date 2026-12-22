"""Areas for tests/profile_union_tangent.rs: profile booleans in shapely, which shares no code
with OCCT.

Run: uv run --no-project --with shapely python profile_union_tangent.py

Each circle is a regular polygon with n sides per quarter. Its area is short by a relative
(pi / 2n)^2 / 6, so the area of the whole converges with 1/n^2. The script prints two
values of n and the Richardson limit of the two.
"""

import math

from shapely.geometry import Polygon, box


def circle(r, x, y):
    return lambda n: Polygon(
        [
            (x + r * math.cos(math.pi * i / (2 * n)), y + r * math.sin(math.pi * i / (2 * n)))
            for i in range(4 * n)
        ]
    )


def rect(w, h, x, y):
    return lambda n: box(x - w / 2, y - h / 2, x + w / 2, y + h / 2)


CASES = {
    "issue": [
        ("+", circle(1, -1, 3)),
        ("+", circle(5, 4, 3)),
        ("+", rect(10, 6, -5, -1)),
        ("+", circle(5, 0, 9)),
        ("+", circle(3, -1, 7)),
    ],
    "disk_in_notch": [
        ("+", rect(4, 4, 2, -3)),
        ("+", circle(5, 0, 0)),
        ("-", circle(1, 4, 0)),
        ("+", circle(3, 0, -2)),
    ],
    "two_regions": [
        ("+", circle(5, 0, -5)),
        ("-", circle(1, 4, -5)),
        ("+", circle(1, -6, -5)),
        ("-", rect(6, 6, 0, -5)),
        ("+", circle(1, -4, -5)),
    ],
}


def area(steps, n):
    shape = steps[0][1](n)
    for op, other in steps[1:]:
        shape = shape.union(other(n)) if op == "+" else shape.difference(other(n))
    return shape.area


for name, steps in CASES.items():
    a, b = area(steps, 16000), area(steps, 64000)
    print(f"{name}: n=16000 {a:.8f}  n=64000 {b:.8f}  limit {b + (b - a) / 15:.8f}")
