# T275: analytic volume of reproducer A of `unmeshable_boolean.rs`.
# A = extrude(P, 12) + cylinder(20, 20) at (70, 0). D is the R20 disk about (70, 0).
# P is the polygon (0, 17.482353), (60.285714, 17.482353), (89.905470, 1.942232),
# (89.905470, -30), (0, -30) plus the circular segment of D beyond the chord between the
# two arc ends (the arc runs clockwise over the top of D, from 119° to 5.6°).
# P ∪ D adds the segment of D beyond the line x = 89.905470 (D reaches x = 90 there; every
# other point of D lies in P: D spans y −20..20 and x 50..90, and above y = 17.482353 only
# the cap between 61° and 119°, which is inside the arc).
# V = 12 · area(P ∪ D) + 8 · area(D)   (the boss rises 8 above the arm top z = 12).
# Run: python3 unmeshable_boolean_a_volume.py (prints A and the pocket case)
import math

R = 20.0
C = (70.0, 0.0)
poly = [
    (0, 17.482353),
    (60.285714, 17.482353),
    (89.905470, 1.942232),
    (89.905470, -30),
    (0, -30),
]


def shoelace(pts):
    s = 0.0
    for (x0, y0), (x1, y1) in zip(pts, pts[1:] + pts[:1]):
        s += x0 * y1 - x1 * y0
    return abs(s) / 2


def segment(theta):
    """Area of a circular segment of D with central angle theta."""
    return R * R / 2 * (theta - math.sin(theta))


def angle(p):
    return math.atan2(p[1] - C[1], p[0] - C[0])


arc = angle(poly[1]) - angle(poly[2])  # 119.06° − 5.57°
half = math.asin(1.942232 / R)  # the chord x = 89.905470 seen from C
area_p = shoelace(poly) + segment(arc)
area_union = area_p + segment(2 * half)
volume = 12 * area_union + 8 * math.pi * R * R
print(f"A {volume!r}")
# Pocket case: extrude(P, 12) − cylinder(20, 6) at (70, 0, 6). The pocket removes
# D ∩ P = D without the segment beyond x = 89.905470, between z = 6 and 12.
pocket = 12 * area_p - 6 * (math.pi * R * R - segment(2 * half))
print(f"pocket {pocket!r}")
