# T277: exact outline and analytic volumes of the checks in `near_coaxial_union.rs`.
# Bosses: C1 = (0, 0) r 10, C2 = (70, 0) r 20, C3 = (92, -36) r 10. Between two bosses a
# concave R80 arc touches both from outside: its centre lies at 80 + r from each boss centre
# (circle-circle intersection, the root away from the bosses' centroid); its tangent point
# on a boss is C + r · (O − C) / |O − C|.
# The outline runs clockwise: C1 → R80 → C2 arc → R80 → C3 arc → R80 → C1 arc (large).
# Area by Green's theorem, exact for circular arcs: for centre c, radius R, angles t0 → t1,
#   ∮ (x dy − y dx) = R (cx (sin t1 − sin t0) − cy (cos t1 − cos t0)) + R² (t1 − t0).
# Volumes: V1 = 12 · A + 8 · π · 10²            (outline extruded 12 + cylinder(10, 20))
#          V3 = 12 · A + 8 · π · (10² + 20² + 10²)  (hull extruded 12 + the three bosses)
# Run: python3 near_coaxial_union.py (prints the outline points to 15 decimals and V1, V3)
import math

C = [((0.0, 0.0), 10.0), ((70.0, 0.0), 20.0), ((92.0, -36.0), 10.0)]
R = 80.0
G = (sum(c[0] for c, _ in C) / 3, sum(c[1] for c, _ in C) / 3)


def outer_centre(a, b):
    (ca, ra), (cb, rb) = a, b
    da, db = R + ra, R + rb
    dx, dy = cb[0] - ca[0], cb[1] - ca[1]
    d = math.hypot(dx, dy)
    x = (da * da - db * db + d * d) / (2 * d)
    h = math.sqrt(da * da - x * x)
    mx, my = ca[0] + x * dx / d, ca[1] + x * dy / d
    roots = [(mx - h * dy / d, my + h * dx / d), (mx + h * dy / d, my - h * dx / d)]
    return max(roots, key=lambda p: math.hypot(p[0] - G[0], p[1] - G[1]))


def touch(boss, o):
    (c, r) = boss
    d = math.hypot(o[0] - c[0], o[1] - c[1])
    return (c[0] + r * (o[0] - c[0]) / d, c[1] + r * (o[1] - c[1]) / d)


def ang(c, p):
    return math.atan2(p[1] - c[1], p[0] - c[0])


def green(c, r, t0, t1):
    return r * (c[0] * (math.sin(t1) - math.sin(t0)) - c[1] * (math.cos(t1) - math.cos(t0))) + r * r * (t1 - t0)


arcs = []  # (centre, radius, start point, end point, concave)
o12, o23, o31 = outer_centre(C[0], C[1]), outer_centre(C[1], C[2]), outer_centre(C[2], C[0])
p1, p2 = touch(C[0], o12), touch(C[1], o12)
p3, p4 = touch(C[1], o23), touch(C[2], o23)
p5, p6 = touch(C[2], o31), touch(C[0], o31)
arcs = [
    (o12, R, p1, p2, True),
    (C[1][0], C[1][1], p2, p3, False),
    (o23, R, p3, p4, True),
    (C[2][0], C[2][1], p4, p5, False),
    (o31, R, p5, p6, True),
    (C[0][0], C[0][1], p6, p1, False),
]
total = 0.0
for c, r, a, b, concave in arcs:
    t0, t1 = ang(c, a), ang(c, b)
    d = t1 - t0
    if concave:  # the short arc, traversed counter-clockwise about its own centre
        d = (d + math.pi) % (2 * math.pi) - math.pi
    else:  # clockwise about the boss
        d = -((-d) % (2 * math.pi))
    total += green(c, r, t0, t0 + d)
area = abs(total) / 2
for i, p in enumerate([p1, p2, p3, p4, p5, p6], 1):
    print(f"p{i} [{p[0]:.15f}, {p[1]:.15f}]")
print(f"area {area!r}")
print(f"V1 {12 * area + 8 * math.pi * 100!r}")
print(f"V3 {12 * area + 8 * math.pi * 600!r}")
