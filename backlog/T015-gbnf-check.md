---
id: T015
title: Machine-check the GBNF grammar
status: done
priority: 11
depends: [T005]
---

## Goal
`grammar/cad.gbnf` is meant for constrained decoding, but no check runs it. A drift between GBNF and parser would make constrained decoding reject valid programs or allow invalid ones.

## Acceptance criteria
- A check loads `grammar/cad.gbnf` with a real GBNF engine (e.g. llama.cpp grammar parser via a pinned Python package, run like the oracle with `uv`) and accepts every `grammar/examples/*.cad`.
- The same check rejects a set of invalid programs that the parser also rejects (missing `=`, unclosed `(`, stray `@`).
- Documented how to run it; if it needs `uv`, it runs next to the oracle self-test, not in the gate.

## Research
- Engine: llama.cpp's own `test-gbnf-validator` (`tests/test-gbnf-validator.cpp`). It calls `llama_grammar_init_impl(nullptr, grammar, "root", ...)` and feeds the input code point by code point through `llama_grammar_accept`, the same code that constrains decoding. It prints "Input string is valid/invalid according to the grammar." and exits 0 either way; a grammar that does not parse prints "Failed to initialize llama_grammar".
- Pin: llama.cpp tag `v1.2.0`, commit `7b923e60af99239b876f33c192b736623ab573cf` (the peeled commit; `d05926e6…` is the annotated tag object). Source tarball from `codeload.github.com`, built once with `cmake==4.5.1` and `ninja==1.13.2` from PyPI (no system cmake on the host), target `test-gbnf-validator` only, cached in `grammar/check/.cache/` (gitignored).
- Layout: a separate `uv` project `grammar/check/` (pytest), next to `oracle/`. Not in the gate: it needs `uv`, network on the first run and a C++ build (~1–2 min).
- Shared negative fixtures `grammar/invalid/*.cad` (missing `=`, unclosed `(`, stray `@`). A Rust test in the gate asserts that `cad_lang::parse` rejects each; the GBNF check asserts that llama.cpp rejects each. So both sides use the same programs.
- Rejected: `llguidance` (has a GBNF→Lark converter, but turns `ws`/`nl` into lexemes: different semantics from llama.cpp's character-level PDA); `xgrammar` (pulls torch/transformers; its EBNF dialect is not llama.cpp's parser); `llama-cpp-python` (builds the same library from source, but the grammar functions are unexported C++ symbols).
- Edge cases: a grammar parse error must raise, never count as "rejected" (else the negative checks pass vacuously). The UTF-8 `°` in a comment of `turned_shaft.cad`. Long runs of spaces before trailing comments (several adjacent `ws` rules).

## Result
- Built: `grammar/check/` (uv project). `llama_gbnf.py` downloads llama.cpp at commit `7b923e6` (tag v1.2.0), builds `test-gbnf-validator` with PyPI cmake/ninja into `.cache/`, and runs it. Shared negative fixtures `grammar/invalid/{missing_equals,unclosed_paren,stray_at}.cad`.
- Checks: 16 pytest (9 examples accepted, 3 invalid rejected, fixture set, broken grammar raises, trivial-grammar sanity, non-ASCII rejection without a crash) + gate test `grammar_invalid_programs_are_parse_errors`.
- Numbers: first run ~23 s (download + build), later runs ~0.3 s. `cad.gbnf` needed no change: all 9 examples passed on the first run.
- Docs: README section "GBNF check"; `next-task` Verify step runs it after syntax changes.
- Known limits: needs network on the first run; no tarball checksum (commit-addressed URL). Drift found: the parser accepts newlines inside `( )`/`[ ]`, the GBNF does not → T053.
