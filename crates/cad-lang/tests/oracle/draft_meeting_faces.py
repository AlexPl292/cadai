# T230 oracle: reproducer A of `draft_meeting_faces.rs` with the body only 55 tall (the way
# out that the error names). The two side planes of the trapezoid are drafted 15° about XY.
# Run: cd oracle && uv run measure.py ../crates/cad-lang/tests/oracle/draft_meeting_faces.py
# Measured (Gauss-Kronrod volume of measure.py): volume 155787.46855864994, valid, 1 solid,
# 6 faces (5 planes, 1 cylinder).
from math import cos, radians, tan

from build123d import Axis, Circle, Plane, Polygon, Pos, Solid, extrude

ang = radians(15)
w2 = 62.5 - 25 / cos(ang)
t = 110 * tan(ang)
trap = Polygon((-w2, 0), (w2, 0), (w2 - t, -110), (-w2 + t, -110), align=None)
profile = trap & (Pos(0, -25) * Circle(50))
body = extrude(profile, 55, dir=(0, 0, 1))
assert abs(body.bounding_box().min.Z) < 1e-9, body.bounding_box()
sides = [
    f
    for f in body.faces().filter_by(Axis.Z, reverse=True)
    if f.geom_type.name == "PLANE" and abs(f.center().Y) > 1e-6
]
assert len(sides) == 2, sides
result = body.solid().draft(sides, Plane.XY, 15)
assert isinstance(result, Solid) and result.is_valid
