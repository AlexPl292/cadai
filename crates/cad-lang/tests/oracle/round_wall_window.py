# T212 oracle: volumes of the R2 rounds on the rims of a window that ends at a ring wall.
# Analytic formulas, integrated by quadrature in two ways (they must agree). No CAD kernel.
# Run: oracle/.venv/bin/python crates/cad-lang/tests/oracle/round_wall_window.py
#
# Part: ring = disc R25 around the Y axis, y -15..15. Arm = half disc R15 at x = -50.5 plus
# the rectangle x -50.5..0, y -15..15, 15 high from z = z0. Window through the arm: x from
# -30, y -7..7, R2 corners at x = -30, up to the ring wall (the ring stays whole). At height
# z the ring wall is at x = -w(z), w = sqrt(625 - z^2).
#
# Round of a rim: S = {0 <= t, d <= 2, (t - 2)^2 + (d - 2)^2 >= 4}, t = depth from the rim
# plane, d = distance from the window wall, area 4 - pi. It removes
#   - two side lines from x = -28 up to the ring wall: 2 * int_S (28 - w(z)),
#   - the end line, 10 long: 10 * (4 - pi),
#   - two R2 corner arcs of 90 degrees (Pappus): 2 * (pi / 2) * int_S (2 + d),
# with z = z0 + t (bottom rim) or z = z0 + 15 - t (top rim).
import math

from scipy.integrate import dblquad, quad

OPT = {"epsabs": 1e-12, "epsrel": 1e-12}


def w(z):
    return math.sqrt(625.0 - z * z)


def g(t):
    """Width of S at depth t."""
    return 2.0 - math.sqrt(max(0.0, 4.0 - (t - 2.0) ** 2))


def agree(a, b):
    assert abs(a - b) <= 1e-9 * abs(b), (a, b)
    return a


def body(z0):
    # By solids: ring + the arm outside the ring - the window outside the ring.
    # Area of the disc between two heights, on the side x < 0, by the antiderivative of w.
    def prim(z):
        return (z * w(z) + 625.0 * math.asin(z / 25.0)) / 2.0

    half = prim(z0 + 15.0) - prim(z0)
    arm = 15.0 * (math.pi * 225.0 / 2.0 + 30.0 * 50.5) - 30.0 * half
    window = 15.0 * (14.0 * 30.0 - 2.0 * (4.0 - math.pi)) - 14.0 * half
    solids = math.pi * 625.0 * 30.0 + arm - window

    # By levels in z.
    def extra(z):
        return (
            math.pi * 225.0 / 2.0
            + 30.0 * (50.5 - w(z))
            - (14.0 * (30.0 - w(z)) - 2.0 * (4.0 - math.pi))
        )

    levels = (
        quad(lambda a: 60.0 * (25.0 * math.cos(a)) ** 2, -math.pi / 2, math.pi / 2, **OPT)[0]
        + quad(extra, z0, z0 + 15.0, **OPT)[0]
    )
    return agree(solids, levels)


def rim(z_of):
    """Volume the round of one rim removes; `z_of(t)` is the height at depth t."""
    area = 4.0 - math.pi
    lines = dblquad(lambda d, t: 28.0 - w(z_of(t)), 0, 2, 0, g, **OPT)[0]
    arcs = dblquad(lambda d, t: 2.0 + d, 0, 2, 0, g, **OPT)[0]
    pieces = 2.0 * lines + 10.0 * area + math.pi * arcs

    # By levels: at depth t the window outline grows by g(t).
    def grown(t):
        e = g(t)
        return 2.0 * e * (28.0 - w(z_of(t))) + 10.0 * e + math.pi / 2.0 * ((2.0 + e) ** 2 - 4.0)

    return agree(pieces, quad(grown, 0, 2, **OPT)[0])


def recess():
    """z0 = -25, the ring only 20 wide (y -10..10), and a recess R1.2, 3 deep, in the arm top
    at (-w(-10), 12.5): beside the ring, across the extension of its wall. R1 rounds on the
    top window rim and on the recess rim; the two do not meet, so the changes add."""

    def prim(z):
        return (z * w(z) + 625.0 * math.asin(z / 25.0)) / 2.0

    # Without the ring slices |y| = 10..15 the arm fills x -w(z)..0 there.
    v = body(-25.0) - 10.0 * math.pi * 625.0 + 10.0 * (prim(-10.0) - prim(-25.0))

    def g1(t):
        return 1.0 - math.sqrt(max(0.0, 1.0 - (t - 1.0) ** 2))

    # Levels: the outline grows by g1(t); lines from x = -28 up to the ring wall.
    def grown(t):
        e = g1(t)
        return (
            2.0 * e * (28.0 - w(-10.0 - t))
            + 10.0 * e
            + math.pi / 2.0 * ((2.0 + e) ** 2 - 4.0)
            + math.pi * ((1.2 + e) ** 2 - 1.2**2)
        )

    by_levels = quad(grown, 0, 1, **OPT)[0]
    # Pappus with the section S of R1: area 1 - pi/4, first moment 5/6 - pi/4.
    area, moment = 1.0 - math.pi / 4.0, 5.0 / 6.0 - math.pi / 4.0
    lines = dblquad(lambda d, t: 28.0 - w(-10.0 - t), 0, 1, 0, g1, **OPT)[0]
    pieces = (
        2.0 * lines
        + 10.0 * area
        + math.pi * (2.0 * area + moment)
        + 2.0 * math.pi * (1.2 * area + moment)
    )
    return v - math.pi * 1.2**2 * 3.0 - agree(pieces, by_levels)


if __name__ == "__main__":
    print(f"recess {recess()!r}")
    # z0 = -25: the arm's bottom face touches the ring along x = 0 (tangent junction).
    # z0 = -20: both rims meet the ring wall at an ordinary angle.
    for z0 in (-25.0, -20.0):
        v = body(z0)
        bottom = rim(lambda t: z0 + t)
        top = rim(lambda t: z0 + 15.0 - t)
        print(f"z0 {z0}: body {v!r}")
        print(f"  bottom {v - bottom!r}")
        print(f"  top    {v - top!r}")
        print(f"  both   {v - bottom - top!r}")
