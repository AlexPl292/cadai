from build123d import *
result = Box(10,10,10, align=Align.MIN) - Pos(5,5,-5)*Cylinder(2, 20, align=(Align.CENTER, Align.CENTER, Align.MIN))
