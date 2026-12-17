"""Run a build123d script and print reference metrics as JSON.

Usage: uv run measure.py <script.py> [--step <out.step>]

The script binds the part to the global `result` (a build123d Shape or a BuildPart).
Output keys: volume, area, bbox {min, max}, face_count, edge_count, vertex_count,
is_valid, solids (solid count), face_types {GEOM_TYPE: count}.
"""

import argparse
import contextlib
import json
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


def metrics(shape) -> dict:
    bbox = shape.bounding_box(optimal=True)
    face_types = Counter(f.geom_type.name for f in shape.faces())
    return {
        "volume": precise_volume(shape),
        "area": shape.area,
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
    parser.add_argument("script", type=Path, help="build123d script that sets `result`")
    parser.add_argument("--step", type=Path, help="also write the part as STEP here")
    args = parser.parse_args(argv)
    try:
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
