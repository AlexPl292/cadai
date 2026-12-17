# Pipe elbow: disk r 3 at x 10 on XZ turned 90° about Z (toward +Y), plus a straight leg
# of length 15 extruded from the same disk along the XZ normal (−Y).
from build123d import Axis, Circle, Plane, Pos, extrude, revolve

disk = Plane.XZ * Pos(10, 0) * Circle(3)
bend = revolve(disk, Axis.Z, 90)
leg = extrude(disk, amount=15)
result = bend + leg
# Analytic cross-check: bend pi*9 * (2*pi*10/4) = 45*pi^2 (Pappus), leg pi*9*15 = 135*pi.
# V = 45*pi^2 + 135*pi.
