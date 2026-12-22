# T223 oracle: volumes of rim rounds of a pocket with sharp corners that runs into a wall.
# Analytic formulas, integrated by quadrature in two ways (they must agree). No CAD kernel,
# except `free_pocket` (OCCT's own fillet of a pocket with no wall near, a third check of
# the mitre).
# Run: oracle/.venv/bin/python crates/cad-lang/tests/oracle/sharp_pocket_corner.py
#
# Round of radius r on a rim: S = {0 <= t, d <= r, (t - r)^2 + (d - r)^2 >= r^2}, t = depth
# below the rim plane, d = distance from the pocket wall. At depth t the round removes the
# strip d < g(t) along each wall. At a sharp inner corner two rounds meet in a mitre: a point
# beyond the corner goes only when both rounds remove it. So the pocket outline at depth t
# is the outline with every line moved out by g(t), the corners kept sharp. A corner of angle
# q adds the kite g^2 * cot(q / 2); in volume 2 * cot(q / 2) * int_S d dS.
import math
import sys

from scipy.integrate import dblquad, quad

OPT = {"epsabs": 1e-12, "epsrel": 1e-12}


def agree(a, b, tol=1e-9):
    assert abs(a - b) <= tol * abs(b), (a, b)
    return a


def g(t, r):
    """Width of S at depth t."""
    return r - math.sqrt(max(0.0, r * r - (t - r) ** 2))


def over_section(f, r):
    """Integral of f(d, t) over S."""
    return dblquad(f, 0, r, 0, lambda t: g(t, r), **OPT)[0]


def shoelace(p):
    return 0.5 * sum(
        p[i][0] * p[(i + 1) % len(p)][1] - p[(i + 1) % len(p)][0] * p[i][1] for i in range(len(p))
    )


def grown(p, moved, e):
    """Counter-clockwise polygon p with the sides in `moved` (i: p[i] -> p[i+1]) moved out by e."""
    lines = []
    for i in range(len(p)):
        (x0, y0), (x1, y1) = p[i], p[(i + 1) % len(p)]
        n = math.hypot(x1 - x0, y1 - y0)
        nx, ny = (y1 - y0) / n, -(x1 - x0) / n
        lines.append((nx, ny, nx * x0 + ny * y0 + (e if i in moved else 0.0)))
    out = []
    for i in range(len(p)):
        a, b, c = lines[i - 1]
        k, m, n = lines[i]
        det = a * m - b * k
        out.append(((c * m - b * n) / det, (a * n - c * k) / det))
    return out


# --- Slot cut through a foot round, up to the wall x = 20 (reproducer A) ---
# Box 60 x 40 x 10, tower x 0..20 up to z = 22, foot round of radius R along the tower.
# Pocket z >= 3 from x = 20, y 16..24. The rim: side lines on z = 10 from x = 20 + R, side
# arcs over the foot round (axis x = 20 + R, z = 10 + R), the far end. An arc's round at depth
# t is at distance R + t from the foot axis; the plane x = 20 cuts it at the angle
# asin(R / (R + t)).


def slot(foot, far, r=1.0, rounded=0.0):
    """far: x of the far corners at y = 16 and y = 24. rounded: radius of the corner at
    y = 24 (right angle only)."""
    x0, x1 = far
    outline = [(20.0, 16.0), (x0, 16.0), (x1, 24.0), (20.0, 24.0)]
    corner = 1.0 - math.pi / 4.0
    pocket = 7.0 * (shoelace(outline) - corner * rounded**2)
    body = 60 * 40 * 10 + 20 * 40 * 12 + corner * foot**2 * (40.0 - 8.0) - pocket

    arcs = 2.0 * over_section(lambda d, t: (foot + t) * math.asin(foot / (foot + t)), r)

    # Pieces: lengths of the lines, kites at the corners.
    end = math.hypot(x1 - x0, 8.0)
    q0 = math.atan2(8.0, x0 - x1)  # angle of the corner (x0, 16)
    area = corner * r * r
    moment = over_section(lambda d, t: d, r)
    agree(moment, r**3 * (0.5 - math.pi / 4.0 + 1.0 / 3.0))
    lines = (x0 - 20.0 - foot) + (x1 - 20.0 - foot) + end - 2.0 * rounded
    pieces = lines * area + 2.0 * moment / math.tan(q0 / 2.0)
    if rounded:
        pieces += math.pi / 2.0 * (rounded * area + moment)
    else:
        pieces += 2.0 * moment / math.tan((math.pi - q0) / 2.0)

    # Levels: area of the outline (from x = 20 + foot on) with its lines moved out.
    flat = [(20.0 + foot, 16.0), (x0, 16.0), (x1, 24.0), (20.0 + foot, 24.0)]

    def level(t):
        e = g(t, r)
        a = shoelace(grown(flat, {0, 1, 2}, e)) - shoelace(flat)
        if rounded:  # an arc of radius rounded + e in place of the sharp corner
            a -= corner * ((rounded + e) ** 2 - rounded**2)
        return a

    agree(pieces, quad(level, 0, r, **OPT)[0])
    return body, body - pieces - arcs


# --- Window that ends at a ring wall R25 (reproducer B, round_wall_window.py) ---


def w(z):
    return math.sqrt(625.0 - z * z)


def window(rounded):
    """Body volume and the rim's round of R2 at the bottom (z = -25) and the top (z = -10).
    Window x from -30 to the ring wall x = -w(z), y -7..7; `rounded`: number of its corners
    at x = -30 with R2, the others are sharp."""

    def prim(z):
        return (z * w(z) + 625.0 * math.asin(z / 25.0)) / 2.0

    half = prim(-10.0) - prim(-25.0)
    loss = rounded * (4.0 - math.pi)
    body = agree(
        math.pi * 625.0 * 30.0
        + 15.0 * (math.pi * 225.0 / 2.0 + 30.0 * 50.5)
        - 30.0 * half
        - (15.0 * (14.0 * 30.0 - loss) - 14.0 * half),
        math.pi * 625.0 * 30.0
        + quad(
            lambda z: math.pi * 225.0 / 2.0
            + 30.0 * (50.5 - w(z))
            - 14.0 * (30.0 - w(z))
            + loss,
            -25.0,
            -10.0,
            **OPT,
        )[0],
    )
    area = 4.0 - math.pi
    moment = over_section(lambda d, t: d, 2.0)

    def rim(z_of):
        pieces = (
            2.0 * over_section(lambda d, t: 30.0 - w(z_of(t)), 2.0)
            + 14.0 * area
            - 4.0 * rounded * area
            + rounded * math.pi / 2.0 * (2.0 * area + moment)
            + (2 - rounded) * 2.0 * moment
        )

        def level(t):
            e = g(t, 2.0)
            x = -w(z_of(t))
            box = [(-30.0, -7.0), (x, -7.0), (x, 7.0), (-30.0, 7.0)]
            a = shoelace(grown(box, {0, 2, 3}, e)) - shoelace(box)
            return a - rounded * (1.0 - math.pi / 4.0) * ((2.0 + e) ** 2 - 4.0)

        return agree(pieces, quad(level, 0, 2, **OPT)[0])

    return body, rim(lambda t: -25.0 + t), rim(lambda t: -10.0 - t)


def free_pocket(shift):
    """The mitre at 60 and 120 degrees against OCCT's own fillet, no wall near."""
    from build123d import Axis, Plane, Polygon, Pos, Box, extrude, fillet, Align
    from OCP.BRepGProp import BRepGProp
    from OCP.GProp import GProp_GProps

    p = [(10.0, 16.0), (50.0, 16.0), (50.0 - shift, 24.0), (10.0, 24.0)]
    low = (Align.MIN,) * 3
    part = Box(60, 40, 10, align=low) - extrude(
        Plane.XY.offset(3) * Polygon(*p, align=None), 20
    )
    rim = [
        e
        for e in part.edges().group_by(Axis.Z)[-1]
        if 5 < e.center().X < 55 and 10 < e.center().Y < 30
    ]
    assert len(rim) == 4
    props = GProp_GProps()
    BRepGProp.VolumeProperties_s(fillet(rim, 1.0).wrapped, props, 1e-10)
    body = 24000.0 - 7.0 * shoelace(p)
    ours = body - quad(
        lambda t: shoelace(grown(p, {0, 1, 2, 3}, g(t, 1.0))) - shoelace(p), 0, 1, **OPT
    )[0]
    return agree(ours, props.Mass(), 1e-8)


if __name__ == "__main__":
    slant = 8.0 / math.tan(math.pi / 3.0)
    for name, args in {
        "foot R2": (2.0, (50.0, 50.0)),
        "foot R3": (3.0, (50.0, 50.0)),
        "foot R2, 60 and 120 degrees": (2.0, (50.0, 50.0 - slant)),
        "foot R2, one corner R3": (2.0, (50.0, 50.0), 1.0, 3.0),
    }.items():
        print(name, "body %r rounded %r" % slot(*args))
    for rounded in (0, 1, 2):
        body, bottom, top = window(rounded)
        print(f"window, {rounded} rounded corners: body {body!r}")
        print(f"  bottom {body - bottom!r}")
        print(f"  top    {body - top!r}")
        print(f"  both   {body - bottom - top!r}")
    if "--occt" in sys.argv:
        print("free pocket", free_pocket(slant))
