"""Run a build123d script and print reference metrics as JSON.

Usage: uv run measure.py <script.py | part.step> [--step <out.step>]

The script binds the part to the global `result` (a build123d Shape or a BuildPart).
A `.step`/`.stp` input is read as a STEP file instead of run.
Output keys: volume, area, bbox {min, max}, face_count, edge_count, vertex_count,
is_valid, solids (solid count), face_types {GEOM_TYPE: count}.
"""

import argparse
import contextlib
import json
import math
import runpy
import sys
from collections import Counter
from pathlib import Path


class OracleError(Exception):
    """A user-facing failure; printed as one line, no traceback."""


def load_result(script: Path):
    from build123d import BuildPart, Shape

    if not script.is_file():
        raise OracleError(f"script not found: {script}")
    try:
        # The script's own output goes to stderr; stdout carries only the metrics JSON.
        with contextlib.redirect_stdout(sys.stderr):
            namespace = runpy.run_path(str(script), run_name="__oracle__")
    except SystemExit as e:
        raise OracleError(
            f"{script} called exit({e.code}) before `result` was measured; remove the exit call"
        ) from e
    except Exception as e:  # the user script failed; report its own message
        raise OracleError(f"{script} raised {type(e).__name__}: {e}") from e
    if "result" not in namespace:
        raise OracleError(
            f"{script} does not define `result`; bind the final part to `result`"
        )
    result = namespace["result"]
    if isinstance(result, BuildPart):
        result = result.part
    if not isinstance(result, Shape):
        raise OracleError(
            f"{script}: `result` is a {type(result).__name__}, expected a build123d Shape"
        )
    if not result.solids():
        raise OracleError(
            f"{script}: `result` has no solid; check that the part adds geometry"
        )
    return result


def load_step(path: Path):
    """The shape of a STEP file (an exported part, e.g. of a text-to-cad session)."""
    from build123d import import_step

    if not path.is_file():
        raise OracleError(f"STEP file not found: {path}")
    try:
        # OCCT's reader prints its own progress; stdout carries only the metrics JSON.
        with contextlib.redirect_stdout(sys.stderr):
            shape = import_step(path)
    except Exception as e:
        raise OracleError(f"cannot read {path} as STEP: {e}") from e
    if not shape.solids():
        raise OracleError(f"STEP file {path} has no solid; export the part as a solid")
    return shape


def precise_volume(shape) -> float:
    """Volume by adaptive Gauss-Kronrod integration to a relative error of 1e-9.

    build123d `shape.volume` uses OCCT's fixed-order integration: exact for analytic
    faces, but off by ~1e-4 on faces bounded by B-splines.
    """
    from OCP.BRepGProp import BRepGProp
    from OCP.GProp import GProp_GProps

    props = GProp_GProps()
    BRepGProp.VolumePropertiesGK_s(shape.wrapped, props, 1e-9, False, True)
    return props.Mass()


# Gauss-Kronrod 7-15 nodes and weights (the same rule as `shim.cpp`).
_XGK = (
    0.991455371120812639206854697526329,
    0.949107912342758524526189684047851,
    0.864864423359769072789712788640926,
    0.741531185599394439863864773280788,
    0.586087235467691130294144845693013,
    0.405845151377397166906606412076961,
    0.207784955007898467600689403773245,
)
_WGK = (
    0.022935322010529224963732008058970,
    0.063092092629978553290700663189204,
    0.104790010322250183839876322541518,
    0.140653259715525918745189590510238,
    0.169004726639267902826583426598550,
    0.190350578064785409913256402421014,
    0.204432940075298892414161999234649,
)
_WGK_CENTER = 0.209482141084727828012999174891714
_WG = (
    0.129484966168869693270611432679082,
    0.279705391489276667901467771423780,
    0.381830050505118944950369775488975,
)
_WG_CENTER = 0.417959183673469387755102040816327
# Each piece of an integral stops splitting when |Kronrod − Gauss| is at most the relative
# target times ∫|f| on that piece. The inner integral F(u, v) is computed to 1e-12, so the
# outer integrand carries noise near 1e-12; the outer target stays above that noise, or it
# would split without end.
_INNER_REL = 1e-12
_OUTER_REL = 1e-10
_MAX_DEPTH = 30
# From this depth on (a piece at most 2^-10 of its interval), one adaptive integral
# splits at most _NOISE_PIECES pieces per depth; a further piece that misses its target
# keeps its estimate. A kink, jump or singularity at a point x₀ makes only the pieces
# at or next to x₀ miss (at most 3 per depth); the offset faces of the T121 fixture need
# up to 26 per depth. Evaluation noise makes every piece of a region miss at every depth
# (offset surfaces near a collapsed row give |S_u × S_v| with noise near 1e-10 of its
# size): the count doubles with each depth, and more splits only spend the budget.
# Limit: an integrand with dozens of such points in one C2 interval, or thousands of
# oscillations, also passes the cap and gets about 1e-11 to 1e-9 relative, not 1e-12.
_NOISE_DEPTH = 10
_NOISE_PIECES = 64
# Work bound per face: every Gauss-Kronrod rule (inner and outer) costs one unit. Once the
# budget is spent, no piece splits again and each takes its current estimate, so the area
# is still the best estimate so far. Bound per face: _FACE_BUDGET rules, plus the outer
# rules still due (one per remaining edge piece, plus at most one pending sibling per
# recursion level), each with 15 inner integrals of one rule per piece of the u range.
_FACE_BUDGET = 200000


def _gk15(f, a, b):
    """Kronrod and Gauss estimates of ∫f on [a, b], and the Kronrod estimate of ∫|f|."""
    c, h = 0.5 * (a + b), 0.5 * (b - a)
    fc = f(c)
    k, g, ka = _WGK_CENTER * fc, _WG_CENTER * fc, _WGK_CENTER * abs(fc)
    for j, x in enumerate(_XGK):
        f1, f2 = f(c - h * x), f(c + h * x)
        k += _WGK[j] * (f1 + f2)
        ka += _WGK[j] * (abs(f1) + abs(f2))
        if j % 2 == 1:
            g += _WG[j // 2] * (f1 + f2)
    return k * h, g * h, ka * abs(h)


def _charged_gk15(f, a, b, budget):
    """One rule on [a, b], charged to the face's work budget."""
    budget[0] -= 1
    return _gk15(f, a, b)


def _adaptive(f, a, b, est, rel, floor, depth, budget, splits):
    """`budget` is a one-item list: the rules the face may still use.

    `floor` is the absolute error allowed per unit of the parameter. A piece stops at the
    relative target or at its share of the floor, whichever is larger: an integrand that
    is only noise has no relative accuracy to reach. `splits[d]`: the pieces of depth d
    that this integral has split so far.
    """
    k, g, ka = est
    target = max(rel * ka, floor * abs(b - a))
    if abs(k - g) <= target or depth >= _MAX_DEPTH or budget[0] <= 0:
        return k
    if depth >= _NOISE_DEPTH:
        if splits[depth] >= _NOISE_PIECES:
            return k  # the error is the integrand's noise
        splits[depth] += 1
    m = 0.5 * (a + b)
    left = _charged_gk15(f, a, m, budget)
    right = _charged_gk15(f, m, b, budget)
    return _adaptive(f, a, m, left, rel, floor, depth + 1, budget, splits) + _adaptive(
        f, m, b, right, rel, floor, depth + 1, budget, splits
    )


def _integrate(f, a, b, breaks, rel, budget, floor=0.0) -> float:
    """∫f from a to b, split at the `breaks` inside the range, each piece adaptive."""
    lo, hi = min(a, b), max(a, b)
    points = [lo, *(x for x in breaks if lo < x < hi), hi]
    total = 0.0
    for p, q in zip(points, points[1:]):
        if q > p:
            est = _charged_gk15(f, p, q, budget)
            splits = [0] * _MAX_DEPTH
            total += _adaptive(f, p, q, est, rel, floor, 0, budget, splits)
    return total if b >= a else -total


# An edge whose pcurve spans at most this fraction of the face's v range adds at most
# about that fraction of the area, so Green's ∮F dv skips it. F is noisy on such edges
# (they lie on the face boundary, often where the surface collapses), and the noise would
# spend the face's budget on a term that is zero.
_FLAT_EDGE = 1e-10


def _v_extent(curve) -> float:
    """v extent of the pcurve's bounding box (for splines, of its poles)."""
    from OCP.Bnd import Bnd_Box2d
    from OCP.BndLib import BndLib_Add2dCurve

    box = Bnd_Box2d()
    BndLib_Add2dCurve.Add_s(curve, 0.0, box)
    if box.IsVoid():
        return math.inf
    return box.GetYMax() - box.GetYMin()


def _mean_jacobian(g, umin, umax, vmin, vmax) -> float:
    """Mean of |S_u × S_v| on a 5 × 5 grid of the face's UV box."""
    return (
        sum(
            g(umin + (umax - umin) * (i + 0.5) / 5, vmin + (vmax - vmin) * (j + 0.5) / 5)
            for i in range(5)
            for j in range(5)
        )
        / 25
    )


def _intervals(adaptor, count, fill) -> list[float]:
    from OCP.GeomAbs import GeomAbs_C2
    from OCP.collections import Array1_double

    n = count(GeomAbs_C2)
    arr = Array1_double(1, n + 1)
    fill(arr, GeomAbs_C2)
    return [arr.Value(i) for i in range(1, n + 2)]


def _face_area(face) -> float:
    """Area of one face: Green's theorem in UV, ∮ F(u, v) dv with F = ∫ |S_u × S_v| du.

    F starts at the face's smallest u. Both integrals are adaptive Gauss-Kronrod, split
    at the C2 breaks of the pcurve and of the surface in u. Next to their relative
    targets, both may err by that target times a typical |S_u × S_v| (per unit of u for
    F, per edge times the UV box for ∮), so an integrand that is only noise (an edge
    along which v does not change, a row where the surface collapses to a point) stops
    at once instead of spending the budget.
    """
    from OCP.BRepAdaptor import BRepAdaptor_Curve2d, BRepAdaptor_Surface
    from OCP.BRepTools import BRepTools
    from OCP.GeomAbs import (
        GeomAbs_Cone,
        GeomAbs_Cylinder,
        GeomAbs_Line,
        GeomAbs_Plane,
        GeomAbs_Sphere,
        GeomAbs_SurfaceOfRevolution,
        GeomAbs_Torus,
    )
    from OCP.TopAbs import TopAbs_EDGE, TopAbs_FORWARD, TopAbs_REVERSED
    from OCP.TopExp import TopExp_Explorer
    from OCP.TopoDS import TopoDS
    from OCP.gp import gp_Pnt, gp_Pnt2d, gp_Vec, gp_Vec2d

    face = TopoDS.Face(face.Oriented(TopAbs_FORWARD))
    surf = BRepAdaptor_Surface(face)
    umin, umax, vmin, vmax = BRepTools.UVBounds_s(face)
    p, du, dv = gp_Pnt(), gp_Vec(), gp_Vec()

    def g(u, v):
        surf.D1(u, v, p, du, dv)
        return du.Crossed(dv).Magnitude()

    scale = _mean_jacobian(g, umin, umax, vmin, vmax)
    box_scale = scale * (umax - umin) * (vmax - vmin)
    inner_floor = _INNER_REL * scale
    budget = [_FACE_BUDGET]
    # F has no inner-integral noise on the u-free surfaces below.
    outer_rel = _INNER_REL
    # On these surfaces |S_u × S_v| does not depend on u.
    if surf.GetType() in (
        GeomAbs_Plane,
        GeomAbs_Cylinder,
        GeomAbs_Cone,
        GeomAbs_Sphere,
        GeomAbs_Torus,
        GeomAbs_SurfaceOfRevolution,
    ):

        def big_f(u, v):
            return (u - umin) * g(u, v)

    else:
        breaks = _intervals(surf, surf.NbUIntervals, surf.UIntervals)
        if surf.IsUPeriodic():
            period = surf.UPeriod()
            k0 = math.floor((umin - breaks[-1]) / period) - 1
            k1 = math.ceil((umax - breaks[0]) / period) + 1
            breaks = sorted({x + k * period for k in range(k0, k1 + 1) for x in breaks})

        def big_f(u, v):
            return _integrate(
                lambda s: g(s, v), umin, u, breaks, _INNER_REL, budget, inner_floor
            )

        outer_rel = _OUTER_REL

    total = 0.0
    p2, d2 = gp_Pnt2d(), gp_Vec2d()
    explorer = TopExp_Explorer(face, TopAbs_EDGE)
    while explorer.More():
        edge = TopoDS.Edge(explorer.Current())
        explorer.Next()
        if edge.Orientation() not in (TopAbs_FORWARD, TopAbs_REVERSED):
            continue  # INTERNAL / EXTERNAL edges bound no region
        curve = BRepAdaptor_Curve2d(edge, face)
        if curve.GetType() == GeomAbs_Line and curve.Line().Direction().Y() == 0.0:
            continue  # dv = 0 along the whole edge
        if _v_extent(curve) <= _FLAT_EDGE * (vmax - vmin):
            continue  # dv ≈ 0 along the whole edge: a constant-v spline

        def h(t):
            curve.D1(t, p2, d2)
            return big_f(p2.X(), p2.Y()) * d2.Y()

        t0, t1 = curve.FirstParameter(), curve.LastParameter()
        length = abs(t1 - t0)
        floor = outer_rel * box_scale / length if length > 0 else 0.0
        breaks = _intervals(curve, curve.NbIntervals, curve.Intervals)
        value = _integrate(h, t0, t1, breaks, outer_rel, budget, floor)
        total += -value if edge.Orientation() == TopAbs_REVERSED else value
    return abs(total)


def precise_area(shape) -> float:
    """Surface area, relative error ~1e-12.

    build123d `shape.area` uses OCCT's fixed-order integration, which is off by ~1e-4 on
    extrusions of B-splines and ~2e-5 on planar faces bounded by B-splines.
    """
    from OCP.TopAbs import TopAbs_FACE
    from OCP.TopExp import TopExp_Explorer

    total = 0.0
    explorer = TopExp_Explorer(shape.wrapped, TopAbs_FACE)
    while explorer.More():
        total += _face_area(explorer.Current())
        explorer.Next()
    return total


def metrics(shape) -> dict:
    bbox = shape.bounding_box(optimal=True)
    face_types = Counter(f.geom_type.name for f in shape.faces())
    return {
        "volume": precise_volume(shape),
        "area": precise_area(shape),
        "bbox": {
            "min": [bbox.min.X, bbox.min.Y, bbox.min.Z],
            "max": [bbox.max.X, bbox.max.Y, bbox.max.Z],
        },
        "face_count": len(shape.faces()),
        "edge_count": len(shape.edges()),
        "vertex_count": len(shape.vertices()),
        "is_valid": bool(shape.is_valid),
        "solids": len(shape.solids()),
        "face_types": dict(sorted(face_types.items())),
    }


def main(argv: list[str]) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("script", type=Path, help="build123d script that sets `result`, or a STEP file")
    parser.add_argument("--step", type=Path, help="also write the part as STEP here")
    args = parser.parse_args(argv)
    try:
        if args.script.suffix.lower() in (".step", ".stp"):
            shape = load_step(args.script)
        else:
            shape = load_result(args.script)
        if args.step is not None:
            from build123d import export_step

            try:
                ok = export_step(shape, args.step)
            except Exception as e:
                raise OracleError(
                    f"STEP export to {args.step} failed ({e}); check that the directory exists"
                ) from e
            if not ok:
                raise OracleError(
                    f"STEP export to {args.step} failed; check that the directory exists"
                )
        print(json.dumps(metrics(shape), indent=2))
    except OracleError as e:
        print(f"oracle: {e}", file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
