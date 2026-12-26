# T275 oracle. Reproducers A and B of `unmeshable_boolean.rs`: an arm outline whose R20 arc
# follows the boss circle (endpoints rounded to 6 decimals, so the two are coaxial only to
# ~5e-7), extruded 12, joined with the boss cylinder R20 × 20 at (70, 0).
# Each `radius_arc(to, r, large)` of the cadai program is built here from scratch as a
# three-point arc: the center lies on the chord's normal at sqrt(r² − (chord/2)²) from the
# chord's middle, on the left of the travel direction for a counterclockwise (r > 0) arc
# under 180°, on the right for a clockwise one (large=true swaps the side).
# Run: cd oracle && CASE=<A|B> uv run measure.py \
#   ../crates/cad-lang/tests/oracle/unmeshable_boolean.py
import math
import os

from build123d import Line, Pos, Cylinder, ThreePointArc, Wire, Face, extrude


def radius_arc(p, q, r, large=False):
    mx, my = (p[0] + q[0]) / 2, (p[1] + q[1]) / 2
    dx, dy = q[0] - p[0], q[1] - p[1]
    chord = math.hypot(dx, dy)
    d = math.sqrt(r * r - (chord / 2) ** 2)
    nx, ny = -dy / chord, dx / chord  # left normal
    left = (r > 0) != large
    s = 1 if left else -1
    c = (mx + s * d * nx, my + s * d * ny)
    a0 = math.atan2(p[1] - c[1], p[0] - c[0])
    a1 = math.atan2(q[1] - c[1], q[0] - c[0])
    if r > 0:  # counterclockwise
        sweep = (a1 - a0) % (2 * math.pi)
    else:
        sweep = -((a0 - a1) % (2 * math.pi))
    am = a0 + sweep / 2
    rr = abs(r)
    mid = (c[0] + rr * math.cos(am), c[1] + rr * math.sin(am))
    return ThreePointArc(p, mid, q)


def outline(items):
    """Edges of a closed polyline: items are points or (to, r, large) arcs."""
    edges = []
    prev = items[0]
    for it in items[1:]:
        if len(it) == 3:
            to, r, large = it
            edges.append(radius_arc(prev, to, r, large))
            prev = to
        else:
            edges.append(Line(prev, it))
            prev = it
    return Face(Wire(edges))


CASE = os.environ.get("CASE", "A")
if CASE == "A":
    items = [
        (0, 17.482353),
        (60.285714, 17.482353),
        ((89.905470, 1.942232), -20, False),
        (89.905470, -30),
        (0, -30),
        (0, 17.482353),
    ]
elif CASE == "B":
    items = [
        (2.380952, 9.712418),
        ((60.285714, 17.482353), 80, False),
        ((89.905470, 1.942232), -20, False),
        ((100.614150, -30.920982), 80, False),
        ((83.842795, -41.784462), -10, False),
        ((2.065017, -9.784462), 80, False),
        ((2.380952, 9.712418), -10, True),
    ]
else:
    raise ValueError(f"unknown CASE {CASE}")

# The outline of B runs clockwise; extrude up from z = 0 either way.
arm = extrude(outline(items), 12, dir=(0, 0, 1))
boss = Pos(70, 0, 10) * Cylinder(20, 20)
result = arm + boss
