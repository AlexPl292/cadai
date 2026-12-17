from build123d import Align, Box

result = Box(2, 3, 4, align=Align.MIN)
print("debug volume", result.volume)
