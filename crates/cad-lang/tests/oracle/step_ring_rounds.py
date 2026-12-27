# T281 oracle: the volume of the R2 rounds of the reproducer in `step_ring_rounds.rs`
# (the part of `joined_wall_boss_round.py` with x0 = 30, no hub rounds): the rim of the
# cutout at the plate top z = 8, and the concave step where the plate top meets the ring
# segment's walls (the R12 ends and the R88 inner wall). Each round is the rolling-ball
# round of radius 2, integrated over the plate top in plan (no CAD kernel):
#
# - h(s) = 2 - sqrt(4 - (2 - s)^2): the height of the round's section at plan distance s
#   from the wall (the material a concave round adds, or a convex round removes).
# - Rim (convex, removed): strips along the straight rim edges (length x the section area
#   (1 - pi/4) * 4), sectors at the two sharp hole corners (30, +-20) (exterior angle 90
#   degrees, int_0^2 h(r) r dr), and the band about each R2 corner arc (centre
#   c = (sqrt(86^2 - 18^2), +-18), plan radius 2..4) where it lies inside r < 88 (the ring
#   fills r >= 88).
# - R12 step (concave, added): about each end centre C0 (radius 100 at +-30 degrees), plan
#   radius 12..14, from the normal at the plate side's tangent point (the side line
#   n.p = 17.5, n.C0 = 5.5) to the normal through the origin, where the end meets the R88
#   wall; clipped by the side line (the plate's outline).
# - R88 step (concave, added): plan radius 86..88 about the origin, from the plate top's
#   edge at the rim round (outside the strip y >= 22 and the circle of radius 4 about c)
#   to 30 degrees, where the wall meets the R12 end.
#
# Run: cd oracle && uv run python ../crates/cad-lang/tests/oracle/step_ring_rounds.py
import math

from scipy.integrate import quad
from scipy.optimize import brentq

R = 2.0
AS = (1 - math.pi / 4) * R * R  # section area


def h(s):
    return R - math.sqrt(max(0.0, R * R - (R - s) ** 2))


def q(f, a, b, **kw):
    v, err = quad(f, a, b, epsabs=1e-12, epsrel=1e-12, limit=400, **kw)
    assert err < 1e-8, err
    return v


# Rim.
cx, cy = math.sqrt(86**2 - 18**2), 18.0
lines = 40.0 + 2 * (cx - 30.0)
m1 = q(lambda r: h(r) * r, 0, R)
psi_c = math.atan2(cy, cx)


def corner_inner(a):
    # direction a (angle from +x) from c; the band rho in [2, 4] inside r < 88
    ux, uy = math.cos(a), math.sin(a)
    cu = cx * ux + cy * uy
    rho_max = -cu + math.sqrt(cu * cu - (cx * cx + cy * cy) + 88.0**2)
    top = min(2 * R, rho_max)
    if top <= R:
        return 0.0
    return q(lambda rho: h(rho - R) * rho, R, top)


corner = q(corner_inner, psi_c, math.pi / 2)
rim = AS * lines + 2 * (math.pi / 2) * m1 + 2 * corner

# R12 step.
theta = math.pi - math.acos(5.5 / 100)


def r12_inner(phi):
    c = math.cos(phi)
    top = 14.0 if c <= 12.0 / 14.0 else 12.0 / c
    return q(lambda d: h(d - 12.0) * d, 12.0, top)


r12 = q(r12_inner, 0, theta, points=[math.acos(12 / 14)])


# R88 step.
def dist_core(r, psi):
    x, y = r * math.cos(psi), r * math.sin(psi)
    if x <= cx:
        return y - cy
    return math.hypot(x - cx, y - cy)


def psi_min(r):
    return brentq(lambda p: dist_core(r, p) - 2 * R, psi_c, math.radians(30), xtol=1e-15)


r88 = q(lambda r: h(88.0 - r) * r * (math.radians(30) - psi_min(r)), 86.0, 88.0)

V0 = 101366.62903  # build123d, joined_wall_boss_round.py with T274_PART=body, x0 = 30
print(f"rim     {rim:.6f}  (lines {AS * lines:.6f}, sharp corners {math.pi * m1:.6f}, R2 corners {2 * corner:.6f})")
print(f"R12 one {r12:.6f}  (Pappus without the side clip {theta * AS * (12 + 0.44670):.6f})")
print(f"R88 one {r88:.6f}  (Pappus over 30 - psi_c degrees {(math.radians(30) - psi_c) * AS * (88 - 0.44670):.6f})")
va = V0 - rim + 2 * r12 + 2 * r88
print(f"A = V0 - rim + 2 R12 + 2 R88 = {va:.6f}  (delta {va - V0:.6f})")
print(f"rim + R88 only: {V0 - rim + 2 * r88:.6f}; R12 only: {V0 + 2 * r12:.6f}")
