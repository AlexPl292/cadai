"""Self-test of read_3mf.py on hand-written 3MF packages (3MF core spec 1.3).

Expected values are analytic: the tetrahedron (0,0,0), (10,0,0), (0,10,0), (0,0,10) has
volume 10³/6 and bbox [0,0,0]–[10,10,10].
"""

import json
import subprocess
import sys
import zipfile
from pathlib import Path

import pytest

ORACLE = Path(__file__).resolve().parent.parent
READ = ORACLE / "read_3mf.py"

CONTENT_TYPES = """<?xml version="1.0" encoding="UTF-8"?>
<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types">
<Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/>
<Default Extension="model" ContentType="application/vnd.ms-package.3dmanufacturing-3dmodel+xml"/>
</Types>"""

RELS = """<?xml version="1.0" encoding="UTF-8"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">
<Relationship Target="/3D/3dmodel.model" Id="rel0"
 Type="http://schemas.microsoft.com/3dmanufacturing/2013/01/3dmodel"/>
</Relationships>"""

# Outward-wound faces of the tetrahedron.
TRIANGLES = [(0, 2, 1), (0, 1, 3), (0, 3, 2), (1, 2, 3)]


def model(triangles, unit="millimeter") -> str:
    verts = "".join(
        f'<vertex x="{x}" y="{y}" z="{z}"/>'
        for x, y, z in [(0, 0, 0), (10, 0, 0), (0, 10, 0), (0, 0, 10)]
    )
    tris = "".join(f'<triangle v1="{a}" v2="{b}" v3="{c}"/>' for a, b, c in triangles)
    return (
        '<?xml version="1.0" encoding="UTF-8"?>'
        f'<model unit="{unit}" xmlns="http://schemas.microsoft.com/3dmanufacturing/core/2015/02">'
        f'<resources><object id="1" type="model"><mesh><vertices>{verts}</vertices>'
        f"<triangles>{tris}</triangles></mesh></object></resources>"
        '<build><item objectid="1"/></build></model>'
    )


def package(tmp_path: Path, xml: str) -> Path:
    path = tmp_path / "t.3mf"
    with zipfile.ZipFile(path, "w", zipfile.ZIP_DEFLATED) as z:
        z.writestr("[Content_Types].xml", CONTENT_TYPES)
        z.writestr("_rels/.rels", RELS)
        z.writestr("3D/3dmodel.model", xml)
    return path


def run(path: Path) -> subprocess.CompletedProcess:
    return subprocess.run(
        [sys.executable, str(READ), str(path)], capture_output=True, text=True, cwd=ORACLE
    )


@pytest.fixture
def tmp(tmp_path):
    return tmp_path


def test_reads_a_closed_tetrahedron(tmp):
    proc = run(package(tmp, model(TRIANGLES)))
    assert proc.returncode == 0, proc.stderr
    out = json.loads(proc.stdout)
    assert out["unit"] == "millimeter"
    assert out["build_items"] == 1
    (obj,) = out["objects"]
    assert obj["manifold"] is True
    assert obj["triangles"] == 4
    assert obj["volume"] == pytest.approx(1000 / 6, rel=1e-12)
    assert obj["bbox"] == {"min": [0, 0, 0], "max": [10, 10, 10]}


def test_open_mesh_is_not_manifold(tmp):
    proc = run(package(tmp, model(TRIANGLES[:3])))
    assert proc.returncode == 0, proc.stderr
    assert json.loads(proc.stdout)["objects"][0]["manifold"] is False


def test_unit_is_reported(tmp):
    proc = run(package(tmp, model(TRIANGLES, unit="inch")))
    assert proc.returncode == 0, proc.stderr
    assert json.loads(proc.stdout)["unit"] == "inch"


def test_not_a_3mf_file_is_an_error(tmp):
    bad = tmp / "bad.3mf"
    bad.write_text("not a zip")
    proc = run(bad)
    assert proc.returncode == 1
    assert "lib3mf cannot read" in proc.stderr
