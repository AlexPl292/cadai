# Stepped shaft turned about Z: r 20 for z 0..10, r 12 for z 10..40.
# A 90° V-groove 3 deep at z 23 in the r 12 step; its profile reaches into the air (r 13).
from build123d import Axis, Plane, Polyline, make_face, revolve

body = revolve(
    make_face(Plane.XZ * Polyline((0, 0), (20, 0), (20, 10), (12, 10), (12, 40), (0, 40), close=True)),
    Axis.Z,
)
groove = revolve(make_face(Plane.XZ * Polyline((13, 19), (9, 23), (13, 27), close=True)), Axis.Z)
result = body - groove
# Analytic cross-check: body 400*pi*10 + 144*pi*30 = 8320*pi; the groove removes the triangle
# (12, 20), (9, 23), (12, 26): area 9, centroid r 11, Pappus 2*pi*11*9 = 198*pi. V = 8122*pi.
