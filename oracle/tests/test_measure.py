"""Self-test of the oracle CLI. Expected values are analytic (formulas next to each value)."""

import json
import math
import subprocess
import sys
from pathlib import Path

import pytest

ORACLE = Path(__file__).resolve().parent.parent
MEASURE = ORACLE / "measure.py"
FIXTURES = Path(__file__).resolve().parent / "fixtures"

REL = 1e-9

# Seconds until a run counts as a hang (the same as cad_kernel::testing::HANG_GUARD): only
# for work that either ends in seconds or takes far longer. It does not measure speed.
HANG_GUARD = 300


def run(*args: str) -> subprocess.CompletedProcess:
    return subprocess.run(
        [sys.executable, str(MEASURE), *map(str, args)],
        capture_output=True,
        text=True,
        cwd=ORACLE,
    )


def measure(*args: str) -> dict:
    proc = run(*args)
    assert proc.returncode == 0, proc.stderr
    return json.loads(proc.stdout)


def test_box_2x3x4_metrics():
    m = measure(FIXTURES / "box_2x3x4.py")
    # volume = 2*3*4
    assert m["volume"] == pytest.approx(24.0, rel=REL)
    # area = 2*(2*3 + 2*4 + 3*4)
    assert m["area"] == pytest.approx(52.0, rel=REL)
    # Align.MIN puts the min corner at the origin
    assert m["bbox"]["min"] == pytest.approx([0.0, 0.0, 0.0], abs=1e-6)
    assert m["bbox"]["max"] == pytest.approx([2.0, 3.0, 4.0], abs=1e-6)
    # a box has 6 faces, 12 edges, 8 vertices
    assert m["face_count"] == 6
    assert m["edge_count"] == 12
    assert m["vertex_count"] == 8
    assert m["is_valid"] is True
    assert m["face_types"] == {"PLANE": 6}


def test_solid_count():
    # A box is one solid; two disjoint cubes are two (the benchmark requires one).
    assert measure(FIXTURES / "box_2x3x4.py")["solids"] == 1
    assert measure(FIXTURES / "two_boxes.py")["solids"] == 2


def test_script_output_stays_out_of_json():
    # The script prints; stdout must still be one JSON document. volume = 2*3*4
    assert measure(FIXTURES / "prints.py")["volume"] == pytest.approx(24.0, rel=REL)


def test_cylinder_r1_h2_metrics():
    m = measure(FIXTURES / "cylinder_r1_h2.py")
    # volume = pi * r^2 * h
    assert m["volume"] == pytest.approx(2 * math.pi, rel=1e-6)
    # area = 2*pi*r^2 + 2*pi*r*h
    assert m["area"] == pytest.approx(6 * math.pi, rel=1e-6)
    assert m["bbox"]["min"] == pytest.approx([0.0, 0.0, 0.0], abs=1e-6)
    assert m["bbox"]["max"] == pytest.approx([2.0, 2.0, 2.0], abs=1e-6)
    # 2 caps + 1 lateral face (OCCT keeps one periodic face with a seam)
    assert m["face_count"] == 3
    assert m["face_types"] == {"PLANE": 2, "CYLINDER": 1}
    assert m["is_valid"] is True


def test_sphere_r2_area():
    # area = 4*pi*r^2 (pole edges are degenerate)
    assert measure(FIXTURES / "sphere_r2.py")["area"] == pytest.approx(16 * math.pi, rel=1e-12)


def test_spline_emboss_area_is_exact():
    m = measure(FIXTURES / "spline_emboss.py")
    # Plate 60x40x5: 2*2400 + 2*300 + 2*200 = 5800; straight emboss side 20*3 = 60; the
    # spline side is the spline extruded by 3: 3*L, L = 97.004597010514 (spline length by
    # GCPnts_AbscissaPoint at 1e-12; a curve length, not a surface integral).
    assert m["area"] == pytest.approx(5860 + 3 * 97.004597010514, rel=1e-9)


def test_internal_edge_does_not_change_area():
    # A 10x10 square face with an INTERNAL edge inside: area = 10*10 (OCCT's own
    # BRepGProp skips INTERNAL/EXTERNAL edges; they bound no region).
    sys.path.insert(0, str(ORACLE))
    from build123d import Face
    from measure import precise_area
    from OCP.BRep import BRep_Builder
    from OCP.BRepBuilderAPI import BRepBuilderAPI_MakeEdge, BRepBuilderAPI_MakePolygon
    from OCP.BRepBuilderAPI import BRepBuilderAPI_MakeFace
    from OCP.gp import gp_Pnt
    from OCP.TopAbs import TopAbs_INTERNAL
    from OCP.TopoDS import TopoDS_Wire

    square = BRepBuilderAPI_MakePolygon(
        gp_Pnt(0, 0, 0), gp_Pnt(10, 0, 0), gp_Pnt(10, 10, 0), gp_Pnt(0, 10, 0), True
    ).Wire()
    face = BRepBuilderAPI_MakeFace(square).Face()
    builder = BRep_Builder()
    wire = TopoDS_Wire()
    builder.MakeWire(wire)
    edge = BRepBuilderAPI_MakeEdge(gp_Pnt(2, 2, 0), gp_Pnt(8, 7, 0)).Edge()
    builder.Add(wire, edge.Oriented(TopAbs_INTERNAL))
    face.Free(True)
    builder.Add(face, wire.Oriented(TopAbs_INTERNAL))
    assert precise_area(Face(face)) == pytest.approx(100.0, rel=1e-12)


def test_step_export_roundtrip(tmp_path):
    step = tmp_path / "box.step"
    m = measure(FIXTURES / "box_2x3x4.py", "--step", step)
    assert m["volume"] == pytest.approx(24.0, rel=REL)
    text = step.read_text()
    assert text.startswith("ISO-10303-21;")
    # The exported STEP reads back as the same solid.
    from build123d import import_step

    back = import_step(step)
    assert back.volume == pytest.approx(24.0, rel=1e-6)


def test_missing_result_is_clear_error():
    proc = run(FIXTURES / "no_result.py")
    assert proc.returncode != 0
    assert "result" in proc.stderr
    assert "no_result.py" in proc.stderr
    assert "Traceback" not in proc.stderr


def test_blend_rib_area_finishes_and_is_precise():
    # T067: a fillet blend face whose area integrand is noisy at the 1e-12 level.
    # Expected: BRepGProp.SurfaceProperties_s with eps 1e-10 on the part the script builds
    # in memory (eps 1e-9 / 1e-10 / 1e-11: 6543.449177025256 / 6543.449177011235 /
    # 6543.4491769721, 8e-12 relative). The STEP fixture of cad-kernel is a different
    # value (6543.438949581821): the STEP round trip moves the edges of a 0.002 wide
    # sliver face.
    proc = subprocess.run(
        [sys.executable, str(MEASURE), str(FIXTURES / "blend_rib.py")],
        capture_output=True,
        text=True,
        cwd=ORACLE,
        timeout=HANG_GUARD,
    )
    assert proc.returncode == 0, proc.stderr
    m = json.loads(proc.stdout)
    assert m["area"] == pytest.approx(6543.449177011235, rel=1e-6)


def _noisy_faces(tmp_path):
    # T121 fixture: the 10 slowest faces (8 offset, 1 B-spline, 1 offset of a B-spline
    # row) of the T113 R5 cover shell, from cadai's STEP export:
    #   cad export r5.cad r5.step   (r5.cad = `cover(5)` of crates/cad-lang/tests/slow_shell.rs)
    #   build123d: export_step(Compound([import_step("r5.step").faces()[i] for i in
    #     (13, 30, 39, 43, 44, 45, 50, 51, 52, 54)]), "noisy.step"); gzip -9
    import gzip

    from build123d import import_step

    step = tmp_path / "noisy.step"
    step.write_bytes(gzip.decompress((FIXTURES / "cover_r5_noisy_faces.step.gz").read_bytes()))
    return import_step(step)


def test_offset_faces_area_in_time(tmp_path, monkeypatch):
    # T121: the area of faces whose integrands are only noise on some edges finishes in
    # 10 s (task criterion). The time goes to the Gauss-Kronrod rules; they are counted, not
    # timed, because a time depends on the machine's load (T210). Measured: 181664 rules
    # (1.9 s in T121); 367358 without the cap on deep splits, 438104 without the constant-v
    # edge skip, 1113688 without the absolute floors (28 s before T121).
    sys.path.insert(0, str(ORACLE))
    import measure

    rules = 0
    charged_gk15 = measure._charged_gk15

    def counted(*args):
        nonlocal rules
        rules += 1
        return charged_gk15(*args)

    monkeypatch.setattr(measure, "_charged_gk15", counted)
    measure.precise_area(_noisy_faces(tmp_path))
    assert 0 < rules <= 270_000, f"precise_area took {rules} rules on the noisy faces"


def test_offset_faces_area_converges(tmp_path, monkeypatch):
    # T121: no expected value. The area at the default work budget equals the area at a
    # 10× budget within 1e-10 relative (task criterion); a face that spends its budget on
    # noise leaves its real edges at a coarse estimate.
    sys.path.insert(0, str(ORACLE))
    import measure

    shape = _noisy_faces(tmp_path)
    default = measure.precise_area(shape)
    monkeypatch.setattr(measure, "_FACE_BUDGET", 10 * measure._FACE_BUDGET)
    assert measure.precise_area(shape) == pytest.approx(default, rel=1e-10, abs=0)


def test_offset_faces_area_matches_occt_gauss_kronrod(tmp_path):
    # T121 cross-check that no real edge is skipped (the smallest face is 2e-3 of the
    # total). Expected: OCP BRepGProp.SurfaceProperties_s(shape, props, 1e-12, True) on
    # the fixture, 844.146483988814. OCCT's GK does not converge on these offset faces:
    # eps 1e-9 / 1e-10 / 1e-11 / 1e-12 give 844.1446052988001 / 844.1455922661024 /
    # 844.1455933449768 / 844.146483988814 (2.3e-6 spread), and BRepMesh triangle areas at
    # deflection 1.5625e-5 give 844.143942930257. Tolerance 1e-5 relative: above that
    # spread, far below one face.
    sys.path.insert(0, str(ORACLE))
    from measure import precise_area

    assert precise_area(_noisy_faces(tmp_path)) == pytest.approx(
        844.146483988814, rel=1e-5
    )


def test_interior_singularity_keeps_its_precision():
    # T121 review: an integrable singularity inside an interval, not at a break, is no
    # noise. Exact: ∫₀¹ √|x − x₀| dx = (2/3)(x₀^1.5 + (1 − x₀)^1.5). The base commit
    # (58ce1d9) gives at most 7e-16 relative on such cases; the check allows 1e-12, the
    # target of the inner integral.
    import random

    sys.path.insert(0, str(ORACLE))
    from measure import _integrate

    rng = random.Random(121)
    for _ in range(20):
        x0 = rng.random()
        exact = 2.0 / 3.0 * (x0**1.5 + (1.0 - x0) ** 1.5)
        value = _integrate(
            lambda x: math.sqrt(abs(x - x0)), 0.0, 1.0, [], 1e-12, [200000]
        )
        assert value == pytest.approx(exact, rel=1e-12, abs=0), f"x0 = {x0!r}"


def test_script_exception_is_reported():
    proc = run(FIXTURES / "raises.py")
    assert proc.returncode != 0
    assert "boom from user script" in proc.stderr
    assert "raises.py" in proc.stderr


def test_result_not_a_shape_is_clear_error():
    proc = run(FIXTURES / "result_not_shape.py")
    assert proc.returncode != 0
    assert "int" in proc.stderr
    assert "Traceback" not in proc.stderr


def test_missing_script_file():
    proc = run(FIXTURES / "does_not_exist.py")
    assert proc.returncode != 0
    assert "does_not_exist.py" in proc.stderr
    assert "Traceback" not in proc.stderr


def test_step_write_failure_is_clear_error(tmp_path):
    proc = run(FIXTURES / "box_2x3x4.py", "--step", tmp_path / "missing_dir" / "x.step")
    assert proc.returncode != 0
    assert "missing_dir" in proc.stderr
    assert "Traceback" not in proc.stderr


def test_script_sys_exit_is_error():
    proc = run(FIXTURES / "sys_exit.py")
    assert proc.returncode != 0
    assert proc.stdout == ""
    assert "sys_exit.py" in proc.stderr
    assert "exit" in proc.stderr


def test_step_file_is_measured(tmp_path):
    # T160: a STEP export (text-to-cad sessions) is measured like a script's `result`.
    # The STEP comes from the box fixture through `--step`; same analytic values as above.
    step = tmp_path / "box.step"
    measure(FIXTURES / "box_2x3x4.py", "--step", step)
    m = measure(step)
    # volume = 2*3*4, area = 2*(2*3 + 2*4 + 3*4)
    assert m["volume"] == pytest.approx(24.0, rel=REL)
    assert m["area"] == pytest.approx(52.0, rel=REL)
    assert m["bbox"]["min"] == pytest.approx([0.0, 0.0, 0.0], abs=1e-6)
    assert m["bbox"]["max"] == pytest.approx([2.0, 3.0, 4.0], abs=1e-6)
    assert m["solids"] == 1
    assert m["is_valid"] is True
    assert m["face_types"] == {"PLANE": 6}


def test_step_file_errors_are_clear(tmp_path):
    # The message names the file and says it was read as STEP (not run as a script).
    missing = run(tmp_path / "missing.step")
    assert missing.returncode != 0
    assert "missing.step" in missing.stderr
    assert "STEP" in missing.stderr
    assert "Traceback" not in missing.stderr
    broken = tmp_path / "broken.step"
    broken.write_text("not a step file\n")
    proc = run(broken)
    assert proc.returncode != 0
    assert "broken.step" in proc.stderr
    assert "STEP" in proc.stderr
    assert "Traceback" not in proc.stderr


def test_empty_part_is_rejected():
    # An empty reference would turn into zero-valued expected metrics.
    proc = run(FIXTURES / "empty_part.py")
    assert proc.returncode != 0
    assert "empty_part.py" in proc.stderr
    assert "solid" in proc.stderr
    assert "Traceback" not in proc.stderr
