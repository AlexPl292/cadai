"""Areas for tests/profile_boolean_holes.rs: profile booleans in shapely, which shares no code
with OCCT.

Run: uv run --no-project --with shapely python profile_boolean_holes.py

Each circle is a regular polygon with n sides per quarter. Its area is short by a relative
(pi / 2n)^2 / 6, so the area of the whole converges with 1/n^2. The script prints two
values of n and the Richardson limit of the two.
"""

import math

from shapely.geometry import Polygon


def circle(r, x, y):
    return lambda n: Polygon(
        [
            (x + r * math.cos(math.pi * i / (2 * n)), y + r * math.sin(math.pi * i / (2 * n)))
            for i in range(4 * n)
        ]
    )


CASES = {
    "hole_r2": [
        ("+", circle(3, -2, -5)),
        ("+", circle(2, 0, 0)),
        ("+", circle(4, -6, 0)),
        ("+", circle(4, 0, 5)),
        ("-", circle(2, -2, -4)),
        ("+", circle(2, -6, 2)),
    ],
    "hole_r1": [
        ("+", circle(5, -3, -1)),
        ("+", circle(5, 5, 4)),
        ("-", circle(1, -3, -5)),
        ("+", circle(5, 7, -1)),
        ("+", circle(5, -3, 9)),
    ],
}


def area(steps, n):
    shape = steps[0][1](n)
    for op, other in steps[1:]:
        shape = shape.union(other(n)) if op == "+" else shape.difference(other(n))
    return shape.area


for name, steps in CASES.items():
    a, b = area(steps, 5000), area(steps, 20000)
    print(f"{name}: n=5000 {a:.8f}  n=20000 {b:.8f}  limit {b + (b - a) / 15:.8f}")
