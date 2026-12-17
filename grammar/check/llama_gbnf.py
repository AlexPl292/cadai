"""Runs llama.cpp's own GBNF validator on `.cad` programs.

The validator is `test-gbnf-validator` from a pinned llama.cpp commit. It is built once
into `.cache/` and reused.
"""

from pathlib import Path

LLAMA_CPP_TAG = "v1.2.0"
LLAMA_CPP_COMMIT = "d05926e610eaa78888e7ef07e34e8c2d3faa8a6c"

CHECK_DIR = Path(__file__).resolve().parent
GRAMMAR_DIR = CHECK_DIR.parent
CACHE_DIR = CHECK_DIR / ".cache"


class GrammarError(RuntimeError):
    """The grammar did not load or the validator gave an unknown answer."""


def validator_path() -> Path:
    """Path of the built `test-gbnf-validator`; builds it on the first call."""
    raise NotImplementedError("T015: build llama.cpp test-gbnf-validator")


def validate(grammar: Path, text: str) -> tuple[bool, str]:
    """(accepted, validator output) for `text` under the GBNF file `grammar`."""
    raise NotImplementedError("T015: run llama.cpp test-gbnf-validator")
