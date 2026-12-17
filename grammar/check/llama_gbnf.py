"""Runs llama.cpp's own GBNF validator on `.cad` programs.

The validator is `test-gbnf-validator` from a pinned llama.cpp commit. It is built once
into `.cache/` and reused.
"""

import shutil
import subprocess
import sys
import tarfile
import tempfile
import urllib.request
from pathlib import Path

LLAMA_CPP_TAG = "v1.2.0"
LLAMA_CPP_COMMIT = "7b923e60af99239b876f33c192b736623ab573cf"
LLAMA_CPP_URL = f"https://codeload.github.com/ggml-org/llama.cpp/tar.gz/{LLAMA_CPP_COMMIT}"

CHECK_DIR = Path(__file__).resolve().parent
GRAMMAR_DIR = CHECK_DIR.parent
CACHE_DIR = CHECK_DIR / ".cache"

VALIDATOR = "test-gbnf-validator"
VALID = "Input string is valid according to the grammar."
INVALID = "Input string is invalid according to the grammar."


class GrammarError(RuntimeError):
    """The grammar did not load or the validator gave an unknown answer."""


def _tool(name: str) -> str:
    """A tool from this project's environment (`cmake`, `ninja`), else from PATH."""
    local = Path(sys.executable).parent / name
    if local.exists():
        return str(local)
    found = shutil.which(name)
    if found is None:
        raise RuntimeError(f"`{name}` not found; run the check with `uv run pytest`")
    return found


def _source(root: Path) -> Path:
    """The llama.cpp source tree at the pinned commit; downloads it once."""
    src = root / "src"
    if src.is_dir():
        return src
    root.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(dir=root) as tmp:
        archive = Path(tmp) / "llama.cpp.tar.gz"
        with urllib.request.urlopen(LLAMA_CPP_URL, timeout=300) as resp, open(archive, "wb") as f:
            shutil.copyfileobj(resp, f)
        out = Path(tmp) / "x"
        with tarfile.open(archive) as tar:
            tar.extractall(out, filter="data")
        (top,) = out.iterdir()
        top.rename(src)
    return src


def validator_path() -> Path:
    """Path of the built `test-gbnf-validator`; builds it on the first call."""
    root = CACHE_DIR / LLAMA_CPP_COMMIT
    exe = root / "build" / "bin" / VALIDATOR
    if exe.exists():
        return exe
    src = _source(root)
    build = root / "build"
    subprocess.run(
        [
            _tool("cmake"),
            "-S", str(src),
            "-B", str(build),
            "-G", "Ninja",
            f"-DCMAKE_MAKE_PROGRAM={_tool('ninja')}",
            "-DCMAKE_BUILD_TYPE=Release",
            "-DBUILD_SHARED_LIBS=OFF",
            "-DLLAMA_BUILD_TESTS=ON",
            "-DLLAMA_BUILD_EXAMPLES=OFF",
            "-DLLAMA_BUILD_TOOLS=OFF",
            "-DLLAMA_BUILD_SERVER=OFF",
            "-DLLAMA_CURL=OFF",
            "-DGGML_METAL=OFF",
            "-DGGML_BLAS=OFF",
        ],
        check=True,
    )
    subprocess.run([_tool("cmake"), "--build", str(build), "--target", VALIDATOR], check=True)
    if not exe.exists():
        raise RuntimeError(f"llama.cpp build finished, but {exe} does not exist")
    return exe


def validate(grammar: Path, text: str) -> tuple[bool, str]:
    """(accepted, validator output) for `text` under the GBNF file `grammar`."""
    exe = validator_path()
    with tempfile.TemporaryDirectory() as tmp:
        inp = Path(tmp) / "input.txt"
        inp.write_bytes(text.encode("utf-8"))
        proc = subprocess.run(
            [str(exe), str(grammar), str(inp)],
            capture_output=True,
            text=True,
            # The validator's error report can split a UTF-8 sequence with an ANSI escape.
            errors="replace",
            timeout=120,
        )
    out = proc.stdout + proc.stderr
    if proc.returncode == 0 and out.startswith(VALID):
        return True, out
    if proc.returncode == 0 and out.startswith(INVALID):
        return False, out
    raise GrammarError(f"{grammar}: validator exit {proc.returncode}:\n{out}")
