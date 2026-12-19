# Snap-fit enclosure, box part (ModelRift T2 shape, our dimensions; bench task snapfit_box).
# PCB 50 x 26, clearance 0.4 per side -> cavity 50.8 x 26.8; walls and floor 2 -> outer
# 54.8 x 30.8 x 25, centred on the origin in XY, floor at z = 0..2, open top.
# Four M2 posts on the floor: d5, z 2..7, centres (+-21.5, +-9.5), each with a d1.6 pilot
# hole 4 deep from the post top (z 3..7).
# USB-C cutout 9.5 x 3.5 through the wall at x = -27.4: y -4.75..4.75, z 8.5..12.
# Snap grooves in the inner face of both long walls: x -5.2..5.2, z 20.8..22.2, 0.5 deep
# (|y| 13.4..13.9).
from build123d import Align, Box, Cylinder, Pos

MIN = (Align.CENTER, Align.CENTER, Align.MIN)

body = Box(54.8, 30.8, 25, align=MIN)
body = body - Pos(0, 0, 2) * Box(50.8, 26.8, 30, align=MIN)
for x in (-21.5, 21.5):
    for y in (-9.5, 9.5):
        body = body + Pos(x, y, 2) * Cylinder(2.5, 5, align=MIN)
        body = body - Pos(x, y, 3) * Cylinder(0.8, 10, align=MIN)
body = body - Pos(-26.4, 0, 8.5) * Box(4, 9.5, 3.5, align=MIN)
for y in (-13.65, 13.65):
    body = body - Pos(0, y, 20.8) * Box(10.4, 0.5, 1.4, align=MIN)

result = body.clean()
# Analytic cross-check:
# outer 54.8*30.8*25 = 42196; cavity 50.8*26.8*23 = 31313.12
# USB-C 9.5*3.5*2 = 66.5; grooves 2*10.4*1.4*0.5 = 14.56
# posts 4*(pi*2.5^2*5 - pi*0.8^2*4) = 114.76*pi
# V = 42196 - 31313.12 - 66.5 - 14.56 + 114.76*pi = 10801.82 + 114.76*pi
