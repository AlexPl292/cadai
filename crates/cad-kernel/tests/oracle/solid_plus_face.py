from build123d import *
# One solid and one loose face, apart from each other.
result = Compound([Box(10, 10, 10, align=Align.MIN), Pos(20, 0, 0) * Rectangle(5, 5)])
