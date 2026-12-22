# T196 oracle: volumes of the R2 rounds that end against a boss wall at a tangent junction.
# Analytic formulas, integrated by quadrature in two orders (they must agree).
# Run: oracle/.venv/bin/python crates/cad-lang/tests/oracle/tangent_junction_rounds.py
#
# Corner section of a convex R2 round, in the frame of its edge: u = depth from the side
# face, w = depth below the top face, S = {0 <= u, w <= 2, (u - 2)^2 + (w - 2)^2 >= 4}.
# Area 4 - pi. For a fixed u the section is w in [0, 2 - sqrt(4 - (u - 2)^2)].
#
# A line round that runs from a square end to a boss wall of radius R that the side face
# touches (or nearly touches: side at distance R - e from the boss axis) removes, at depth
# u, the strip from the square end up to the boss wall: length L - sqrt(R^2 - (R - e - u)^2),
# where L is the distance along the line from the square end to the boss axis foot.
#
# Two rounds that meet at a square convex corner (both edges on the top face, a sharp
# vertical edge) meet in a mitre: the removed material is the union of the two strips, so
# their overlap (2 - sqrt(4 - t^2))^2 dt over t in [0, 2] = 16 - 8/3 - 4 pi is counted once.
# The tangent_junction_nudged.py build123d oracle (OCCT's own fillet, side 7.3 deg off the
# boss) checks this model: `nudged(0.1)` below must equal 23040.586874420685.
import math

from scipy.integrate import dblquad, quad

R = 12.5  # boss radius
FILLET = 2.0
SECTION = 4 - math.pi
OVERLAP = 16 - 8 / 3 - 4 * math.pi


def depth_w(u):
    """Height of the section at depth u."""
    return FILLET - math.sqrt(max(0.0, FILLET**2 - (u - FILLET) ** 2))


def strip(length, e):
    """Volume of one line round from a square end to the boss wall, two ways."""

    def wall(u):
        return length - math.sqrt(R**2 - (R - e - u) ** 2)

    one = quad(lambda u: depth_w(u) * wall(u), 0, FILLET, epsabs=1e-13, epsrel=1e-13)[0]
    two = dblquad(
        lambda u, w: wall(u),
        0,
        FILLET,
        lambda w: 0.0,
        lambda w: FILLET - math.sqrt(max(0.0, FILLET**2 - (w - FILLET) ** 2)),
        epsabs=1e-12,
        epsrel=1e-12,
    )[0]
    assert abs(one - two) <= 1e-9 * abs(one), (one, two)
    return one


def half_width_area(h):
    """Area of the boss disc with x <= centre and |y| <= h."""
    return h * math.sqrt(R**2 - h**2) + R**2 * math.asin(h / R)


def nudged(e):
    """Plate 100 x (25 - 2e) x 6 from x = 0 joined with the boss (h 20) at (100, 0)."""
    h = R - e
    body = 100 * 2 * h * 6 + math.pi * R**2 * 20 - 6 * half_width_area(h)
    return body - 2 * strip(100, e) - SECTION * 2 * h + 2 * OVERLAP


def hull():
    """Hull arm of circle(30) and circle(12.5, at=[125, 0]), h 6, with the boss (h 20)."""
    r1, d = 30.0, 125.0
    s = (r1 - R) / d
    phi = math.acos(s)
    length = math.sqrt(d**2 - (r1 - R) ** 2)
    area = r1**2 * (math.pi - phi) + R**2 * phi + (r1 + R) * length
    body = area * 6 + math.pi * R**2 * (20 - 6)
    theta = 2 * math.pi - 2 * phi
    # Arc round by Pappus: centroid of S at u_bar from the R30 wall.
    u_bar = (20 / 3 - 2 * math.pi) / SECTION
    pappus = SECTION * (r1 - u_bar) * theta
    direct = quad(lambda u: depth_w(u) * (r1 - u) * theta, 0, FILLET, epsabs=1e-13)[0]
    assert abs(pappus - direct) <= 1e-9 * pappus, (pappus, direct)
    return body - pappus - 2 * strip(length, 0.0), area


# T198. Slanted plate: polygon [[0, -h], [100, -h], [100, h], [10, h]] (h = R - e), h 6,
# joined with the boss; R2 rounds of the two sides and the slanted end. The rounds meet at
# the slanted corners in a mitre (the bisector plane of the two side faces): the removed
# material is the union of the infinite strips inside the plate, outside the boss disc.
# All side faces are vertical, so at depth w below the top the removed region is the plate
# outside the disc minus Q(g): the plate shrunk by g(w) = depth_w(w) on the three picked
# sides (a quadrilateral), and Q(g) inside the disc is the half-width area at h - g (the
# slanted end is far from the disc). Volume removed = integral over w of
#   area(plate) - area(Q(g)) - half_width_area(h) + half_width_area(h - g).
# The tangent_junction_slanted_nudged.py build123d oracle (OCCT's own fillet) checks this
# model: `slanted(0.1)` must equal 22303.62544508933.
def slanted(e):
    h = R - e
    dx, dy = 10.0, 2 * h
    length = math.hypot(dx, dy)

    def area_q(g):
        """Plate shrunk by g on both sides and the slanted end: x from the shifted slant to 100."""
        lo, hi = -h + g, h - g

        def x_left(y):
            # Points at depth g from the slant line through (0, -h) with direction (dx, dy).
            return (g * length + dx * (y + h)) / dy

        one = quad(lambda y: 100 - x_left(y), lo, hi, epsabs=1e-13, epsrel=1e-13)[0]
        # Trapezoid: width at the two heights.
        two = (hi - lo) * (200 - x_left(lo) - x_left(hi)) / 2
        assert abs(one - two) <= 1e-9 * abs(two), (one, two)
        return two

    plate_area = area_q(0.0)
    assert abs(plate_area - (100 - 5) * dy) <= 1e-9 * plate_area, plate_area
    body = plate_area * 6 + math.pi * R**2 * 20 - 6 * half_width_area(h)

    def removed_area(w):
        g = depth_w(w)
        return plate_area - area_q(g) - half_width_area(h) + half_width_area(h - g)

    removed = quad(removed_area, 0, FILLET, epsabs=1e-12, epsrel=1e-13)[0]
    return body - removed


def slanted_free(e):
    """slanted(e) with only the two sides picked: both rounds end against the slanted face."""
    h = R - e
    plate_area = 95 * 2 * h
    body = plate_area * 6 + math.pi * R**2 * 20 - 6 * half_width_area(h)

    def x_left(y):
        return 10 * (y + h) / (2 * h)

    def removed_area(w):
        g = depth_w(w)
        lo, hi = -h + g, h - g
        q = (hi - lo) * (200 - x_left(lo) - x_left(hi)) / 2
        return plate_area - q - half_width_area(h) + half_width_area(h - g)

    return body - quad(removed_area, 0, FILLET, epsabs=1e-12, epsrel=1e-13)[0]


def rect_by_levels(e):
    """nudged(e) by the slanted() method (levels in w): both models must agree."""
    h = R - e
    body = 100 * 2 * h * 6 + math.pi * R**2 * 20 - 6 * half_width_area(h)

    def removed_area(w):
        g = depth_w(w)
        return 100 * 2 * h - (100 - g) * (2 * h - 2 * g) - half_width_area(h) + half_width_area(h - g)

    return body - quad(removed_area, 0, FILLET, epsabs=1e-12, epsrel=1e-13)[0]


# T212. Plates tangent to a boss of radius b at (length, 0), h 6, boss h 20, by the levels of
# slanted(): the plate outline shrunk by g(w) on the picked sides, outside the boss disc.
def plate_on(b, length, leg, end_picked):
    """Plate length x 2b with corners at x = 0 cut by `leg` x `leg`; R2 on the two sides and,
    when `end_picked`, on the end line and the two corner lines."""

    def disc(h):
        """Area of the boss disc with x <= centre and |y| <= h."""
        return h * math.sqrt(max(0.0, b**2 - h**2)) + b**2 * math.asin(h / b)

    def outline(g):
        # The corner line moves in by g along its normal: its leg shrinks by (2 - sqrt 2) g.
        cut = max(0.0, leg - (2 - math.sqrt(2)) * g) if leg else 0.0
        return (length - (g if end_picked else 0.0)) * 2 * (b - g) - cut**2

    body = outline(0.0) * 6 + math.pi * b**2 * 20 - 6 * disc(b)

    def removed_area(w):
        g = depth_w(w)
        return outline(0.0) - outline(g) - disc(b) + disc(b - g)

    def by_angle(a):
        # w = 2 (1 - cos a): a second integration, smooth at both ends.
        return removed_area(FILLET * (1 - math.cos(a))) * FILLET * math.sin(a)

    one = quad(removed_area, 0, FILLET, epsabs=1e-11, epsrel=1e-12, limit=200)[0]
    two = quad(by_angle, 0, math.pi / 2, epsabs=1e-11, epsrel=1e-12, limit=200)[0]
    assert abs(one - two) <= 1e-8 * one, (one, two)
    return body - two


if __name__ == "__main__":
    assert abs(plate_on(R, 100.0, 0.0, True) - nudged(0.0)) <= 1e-6
    for leg in (2.0, 4.0):
        print(f"chamfered {leg} =", repr(plate_on(R, 100.0, leg, True)))
    print("strip 2r, sides and end =", repr(plate_on(2.0, 60.0, 0.0, True)))
    print("strip 2r, sides =", repr(plate_on(2.0, 60.0, 0.0, False)))
    print("check nudged(0.1) =", repr(nudged(0.1)), "build123d 23040.586874420685")
    print("check slanted(0.1) =", repr(slanted(0.1)), "build123d 22303.62544508933")
    for e in (0.0, 0.1):
        a, b = nudged(e), rect_by_levels(e)
        assert abs(a - b) <= 1e-9 * a, (e, a, b)
    print("S  slanted(0)    =", repr(slanted(0.0)))
    print("F  slanted_free(0) =", repr(slanted_free(0.0)))
    print("A  nudged(0)     =", repr(nudged(0.0)))
    print("A' nudged(0.001) =", repr(nudged(0.001)))
    v, area = hull()
    print("hull             =", repr(v), "hull area", repr(area))
