from build123d import Align, Box, Compound, Pos

# Two disjoint unit cubes, 2 mm apart along X.
result = Compound(
    [Box(1, 1, 1, align=Align.MIN), Pos(3, 0, 0) * Box(1, 1, 1, align=Align.MIN)]
)
