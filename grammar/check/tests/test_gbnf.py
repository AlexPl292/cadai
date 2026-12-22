"""grammar/cad.gbnf under llama.cpp's GBNF engine agrees with the cadai parser.

Expected values: `grammar/examples/*.cad` parse and evaluate in cadai
(`crates/cad-lang/tests/lang.rs`, `grammar_examples_parse_and_evaluate`), so the GBNF must
accept them. `grammar/invalid/*.cad` are rejected by the cadai parser
(`grammar_invalid_programs_are_parse_errors`), so the GBNF must reject them.
"""

from pathlib import Path

import pytest

from llama_gbnf import GRAMMAR_DIR, GrammarError, validate

GBNF = GRAMMAR_DIR / "cad.gbnf"
EXAMPLES = sorted((GRAMMAR_DIR / "examples").glob("*.cad"))
INVALID = sorted((GRAMMAR_DIR / "invalid").glob("*.cad"))


def test_fixture_sets_are_present():
    assert len(EXAMPLES) >= 3
    assert [p.name for p in INVALID] == [
        "missing_equals.cad",
        "newline_outside_brackets.cad",
        "power_without_exponent.cad",
        "stray_at.cad",
        "unclosed_paren.cad",
    ]


@pytest.mark.parametrize("path", EXAMPLES, ids=lambda p: p.name)
def test_gbnf_accepts_example(path: Path):
    ok, out = validate(GBNF, path.read_text(encoding="utf-8"))
    assert ok, f"{path.name} rejected by cad.gbnf:\n{out}"


@pytest.mark.parametrize("path", INVALID, ids=lambda p: p.name)
def test_gbnf_rejects_invalid(path: Path):
    ok, out = validate(GBNF, path.read_text(encoding="utf-8"))
    assert not ok, f"{path.name} accepted by cad.gbnf"


def test_gbnf_rejects_index_on_a_new_line():
    # T108: the cadai parser rejects an index `[` that starts a new line (a missing `,`
    # between list items), so the GBNF must reject it too.
    ok, _ = validate(GBNF, "p = [\n  [0, 0]\n  [1],\n  [5, 5],\n]\n")
    assert not ok
    ok, _ = validate(GBNF, "p = [\n  [0, 0],\n  [10, 0],\n]\nq = [\n  p[1],\n]\n")
    assert ok


def test_gbnf_rejects_index_after_a_space():
    # T109: the cadai parser rejects an index `[` with a space before it (a missing `,`
    # before a one-item list), so the GBNF must reject it too.
    ok, _ = validate(GBNF, "pts = [[0, 0] [1], [5, 5]]\n")
    assert not ok
    ok, _ = validate(GBNF, "pts = [[0, 0], [3, 5][1], [0, p[1][0]]]\n")
    assert ok


@pytest.mark.parametrize("op", ["**", "^"])
def test_gbnf_power_operator(op: str):
    # T216: both spellings, on a line and in brackets; each side needs an operand.
    for expr in [f"2 {op} 3", f"-2{op}-3{op}2", f"(2\n{op}\n3)", f"v[0] {op} 2"]:
        ok, out = validate(GBNF, f"a = {expr}\n")
        assert ok, f"{expr!r} rejected:\n{out}"
    for expr in [f"2 {op}", f"{op} 2", f"(2 {op})", f"2 {op} * 3", f"2 {op}\n3"]:
        ok, _ = validate(GBNF, f"a = {expr}\n")
        assert not ok, f"{expr!r} accepted"


def test_header_does_not_exclude_newlines_in_brackets():
    # T053: the grammar models newlines inside ( ) and [ ], so the header must not deny it.
    header = [l for l in GBNF.read_text(encoding="utf-8").splitlines() if l.startswith("#")]
    assert not any("not modeled" in l for l in header), header


def test_broken_grammar_is_an_error_not_a_rejection(tmp_path: Path):
    broken = tmp_path / "broken.gbnf"
    broken.write_text('root ::= "a" (\n', encoding="utf-8")
    with pytest.raises(GrammarError):
        validate(broken, "a")


def test_rejected_non_ascii_input_is_a_rejection_not_a_crash():
    # Review check: the validator's error report splits UTF-8 sequences.
    ok, out = validate(GBNF, "# °°\n@\n")
    assert not ok
    assert "invalid" in out


def test_engine_rejects_and_accepts_a_trivial_grammar(tmp_path: Path):
    grammar = tmp_path / "ab.gbnf"
    grammar.write_text('root ::= "a" [b]+\n', encoding="utf-8")
    assert validate(grammar, "abb")[0]
    assert not validate(grammar, "ab@")[0]
    assert not validate(grammar, "a")[0]
