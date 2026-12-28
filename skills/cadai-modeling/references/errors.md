# Common errors and fixes

Every error has `line L, col C`, what failed, and a `Hint:`. Fix the line it names.

## Selection matches the wrong number of items

`face(...)`: expected exactly 1 of the faces, but 2 faces match: ...

- The message lists the matches with centre, size and the statement that made them.
- Add a filter that tells them apart: `">Z"`, `type="circle"`, `radius=3`, `min_x=10`.
- Use the plural form (`faces`, `edges`) when you want all of them.
- `"|Z"` on faces means "normal along Z" (top and bottom), not the side walls. Side walls: `"#Z"`.

## A union gives separate solids

`+` (union) in `b` gives 2 separate solids: the new material does not touch the part ...

- The two bodies do not share a face. Check the `.move(...)` offsets against the sizes.
- Touching along an edge or at a point is not enough. Let them overlap a little or share a face.
- The error names the `+` that made the solids separate. Such a union is a tool: `body = plate + posts` (every member touching `plate`) or `plate - posts` works; the output, `fillet`, `shell`, `hole` or `draft` on it fails.

## A cut removes nothing

`pocket` in `b` removes nothing from `a`: the extruded profile does not overlap the part.

- A pocket cuts against the plane normal. A profile on `XY` at z = 0 under a box cuts into air below it.
- Sketch on the face you cut into: `plane=part.face(">Z")`.
- A cut that splits the part in two is an error too. Make it shallower or move it.
- a - b or a & b that splits is a tool, like a disjoint union: `body - (bar - gap)` works; as the output it fails at its `-` or `&`; `fillet`/`shell` on it fails at that call and names the split's line.
- `a - b` that removes nothing evaluates, with a `warning:` line naming the tool and its bbox; so does `a + b` when `b` lies inside `a` ("adds nothing").
- A boolean that fails or gives a wrong solid is retried (fuzzy, glue, split seams); a `warning:` line names the retry. A fuzzy retry treats faces closer than its value as touching: make such faces coincide exactly.

## The kernel returns a wrong solid

`+` (union) in `r` gives a wrong solid: the kernel returned volume 8000, but ... must have volume ...

- cadai checks every boolean and feature by volume: a union must keep both operands, a cut must remove only the tool, an intersection is never larger than an operand, a fillet, chamfer, shell, draft or `offset2d` must change the part, and no shape may be empty.
- This is a kernel fault, not your mistake. Move or resize one operand slightly, or build the part in another order.

## Fillet or chamfer fails

`fillet` in `b` failed on 4 edges: ... The radius is likely too large ...

- The cause, the largest radius that works (`R≈...`) and the `Hint:` come first; lists of more than 2 edges, faces or points follow the hint (`Selected: 4 edges [...]`).

- The radius must be smaller than the faces next to the edge: for a plate `t` thick, keep the radius below `t / 2` on its top edges.
- Select fewer edges. Fillet the long edges first, in a separate statement from the short ones.
- Do fillets and chamfers after all cuts and pads.

When several edges fail, cadai tries each edge alone and names the ones that fail:

`fillet` in `f` failed on 90 edges. Tried alone and with the selected edges they meet, 2 of them fail with radius 2. ... Failing edges: 2 edges [spline ... at (9.6, 0, -22.6), ...].

- Leave the named edges out of the selection (`min_x=`, `max_z=`, `created_by=`), fillet the rest, then the named ones with a smaller radius.
- "Every edge works alone; the edges fail only together": an order that keeps the full radius is applied with no error (a note names it). Else the error lists the orders cadai tried (each fails) and, when it finds one with a smaller radius, statements that work (cadai ran them): paste them in place of the failing line. Do not retry an order it lists.
- "Rounding those edges before `x` fails too": cadai tried that order. Do not move the round earlier; select both groups in one `fillet` on the part before `x` to get the orders and statements above.

Seams (the line that closes a cylinder face) and smooth edges (a flat side tangent to an arc) have no corner. A fillet skips them; a selection of only such edges is an error: select the sharp edges next to them.

## Face plane coordinates are not where you expect

On a face plane, the origin is the global origin projected onto the face.

- On the top face (`>Z`) local x = global X and local y = global Y.
- On a side face local y = +Z.
- `hole(..., at=[x, y, z])` takes a global point on the face, not plane coordinates.

## Unknown function or argument

`unknown function `foo``. The hint lists the known ones.

- Many build123d and CadQuery names are aliases: `cube`, `translate`, `fuse`, `cut`, `round`.
- Positional arguments come before keyword arguments.

## Syntax

`expected `)` to close the arguments of `box(`, found end of file`.

- One statement per line. A line break inside `( )` or `[ ]` is fine.
- Comments start with `#`.
