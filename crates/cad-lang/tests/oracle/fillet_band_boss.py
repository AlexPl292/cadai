# T122 oracle. Plan (XY): an arc band of width 10 merged with a disk r20 at the origin,
# extruded 10 high (z 0..10). All top rim edges get a fillet of radius r (argument).
#
# Band: line y = -47 from x = -60 to xc, outer arc (centre C = (xc, zc), radius R) up to
# the point T where it is internally tangent to the disk (|C| = R - 20), a radial end
# inside the disk, inner arc (radius R - 10) back to (xc, -37), line y = -37 to x = -60.
# Plan boundary (counter-clockwise): bottom line, outer arc to T, disk circle from T to Q
# (where the inner arc leaves the disk: a reflex corner), inner arc to (xc, -37), top
# line, left side. Convex corners: (-60, -47) and (-60, -37); every other joint is
# tangent, except Q.
#
# Each rim fillet is a tube whose section at height z in [10 - r, 10] is its wall moved
# inward by d(z) = r - sqrt(r^2 - (z - 10 + r)^2). The vertical edges are not filleted, so
# adjacent tubes end where they intersect: the cross-section is the plan offset inward by
# d(z) with every corner mitred (offset curves extended to their intersection), at the
# convex corners and at Q alike. This is the shape a fillet of edges only gives (OCCT,
# build123d); a full rolling-ball blend would round Q with radius d instead (`--round`
# prints that variant, for comparison only). The offset of each line or arc is a line or
# a concentric arc, so the area A(d) follows from Green's theorem in closed form. Then
#   V = A(0) (10 - r) + integral_0^r A(d(s)) ds,  s = z - 10 + r,
# and with s = r sin(phi): ds = r cos(phi) dphi, d = r (1 - cos(phi)), a smooth integrand.
# Gauss-Legendre with 16 and 32 points must agree. A(0) is cross-checked against the
# build123d area of the plan face.
#
# Run: cd oracle && uv run python ../crates/cad-lang/tests/oracle/fillet_band_boss.py 1
import math
import sys

import numpy as np
from build123d import Circle, Polyline, ThreePointArc, Wire, make_face

r = float(sys.argv[1]) if len(sys.argv) > 1 else 1.0
H = 10.0

xc = -35.5
R = (xc * xc + 47 * 47 - 400) / (94 - 40)
zc = -47 + R
dist_c = math.hypot(xc, zc)
assert abs(dist_c - (R - 20)) < 1e-12

# Q: the intersection of the circle |p| = 20 with |p - C| = R - 10 on the clockwise side
# of the ray from C through the origin.
# Both points are p = a * c_hat + (+-h) * n_hat, a = p . c_hat.
a = (dist_c**2 + 20**2 - (R - 10) ** 2) / (2 * dist_c)
c_hat = np.array([xc, zc]) / dist_c
n_hat = np.array([-c_hat[1], c_hat[0]])
h = math.sqrt(20**2 - a**2)
candidates = [a * c_hat + s * h * n_hat for s in (1, -1)]
C = np.array([xc, zc])
alpha_t = math.atan2(-zc, -xc)  # direction C -> T (and O -> T)


def angle_about_c(p):
    return math.atan2(p[1] - zc, p[0] - xc)


# The inner arc runs from angle alpha_t (inside the disk) clockwise to -pi/2.
Q = next(p for p in candidates if -math.pi / 2 < angle_about_c(p) < alpha_t)
assert abs(np.linalg.norm(Q) - 20) < 1e-9 and abs(np.linalg.norm(Q - C) - (R - 10)) < 1e-9


def arc_term(cx, cy, rho, a0, sweep):
    """Integral of (x dy - y dx) / 2 along an arc from angle a0 by a signed sweep."""
    a1 = a0 + sweep
    return 0.5 * (
        rho * rho * sweep + rho * (cx * (math.sin(a1) - math.sin(a0)) - cy * (math.cos(a1) - math.cos(a0)))
    )


def seg_term(p, q):
    return 0.5 * (p[0] * q[1] - p[1] * q[0])


def ccw(sweep):
    return sweep % (2 * math.pi)


def cw(sweep):
    return -((-sweep) % (2 * math.pi))


def meet(rho_o, rho_c):
    """The point with |p| = rho_o, |p - C| = rho_c on the side of Q."""
    a = (dist_c**2 + rho_o**2 - rho_c**2) / (2 * dist_c)
    h = math.sqrt(rho_o**2 - a**2)
    return next(p for p in (a * c_hat + s * h * n_hat for s in (1, -1)) if -math.pi / 2 < angle_about_c(p) < alpha_t)


ROUND = "--round" in sys.argv


def area(d):
    total = arc_term(xc, zc, R - d, -math.pi / 2, ccw(alpha_t + math.pi / 2))
    if ROUND:
        beta_q = math.atan2(Q[1], Q[0])
        u = (Q - C) / np.linalg.norm(Q - C)
        gamma_q = math.atan2(u[1], u[0])
    else:
        q_d = meet(20 - d, R - 10 + d)
        beta_q = math.atan2(q_d[1], q_d[0])
        gamma_q = math.atan2(q_d[1] - zc, q_d[0] - xc)
    total += arc_term(0, 0, 20 - d, alpha_t, ccw(beta_q - alpha_t))
    if ROUND and d > 0:
        total += arc_term(Q[0], Q[1], d, beta_q + math.pi, cw(gamma_q - beta_q - math.pi))
    total += arc_term(xc, zc, R - 10 + d, gamma_q, cw(-math.pi / 2 - gamma_q))
    corners = [(xc, -37 - d), (-60 + d, -37 - d), (-60 + d, -47 + d), (xc, -47 + d)]
    for p, q in zip(corners, corners[1:]):
        total += seg_term(p, q)
    return total


def at(rad, ang):
    return (xc + rad * math.sin(ang), zc - rad * math.cos(ang))


t = math.atan2(-xc, zc)
band = make_face(
    Wire(
        [
            Polyline((-60, -47), (xc, -47)).edges()[0],
            ThreePointArc((xc, -47), at(R, t / 2), at(R, t)),
            Polyline(at(R, t), at(R - 10, t)).edges()[0],
            ThreePointArc(at(R - 10, t), at(R - 10, t / 2), (xc, -37)),
            *Polyline((xc, -37), (-60, -37), (-60, -47)).edges(),
        ]
    )
)
plan_area = (band + Circle(20)).area
assert abs(plan_area - area(0)) < 1e-9 * plan_area, (plan_area, area(0))


def integral(n):
    x, w = np.polynomial.legendre.leggauss(n)
    phi = (x + 1) * math.pi / 4
    wt = w * math.pi / 4
    return sum(wi * area(r * (1 - math.cos(p))) * r * math.cos(p) for p, wi in zip(phi, wt))


coarse, fine = integral(16), integral(32)
assert abs(coarse - fine) < 1e-12 * fine, (coarse, fine)
volume = area(0) * (H - r) + fine
print(f"r = {r}: A(0) = {area(0):.12f} (build123d {plan_area:.12f}), volume = {volume:.10f}")
