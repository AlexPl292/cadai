//! T132: language density. The golden corpus written in cadai costs at most 0.8 × the tokens
//! of the same parts written in build123d.
//!
//! Corpus: every `evals/parts/<part>/` holds `model.cad` (cadai) and `oracle.py` (build123d,
//! the independent oracle of the same part).
//! Token proxy: characters / 4, as in the T131 token budget. Counted text is the code a model
//! must write: comment lines, blank lines and trailing comments are dropped; Python import
//! lines stay (a build123d script does not run without them).
//! Target 0.8 comes from the task (T132 acceptance criteria), not from cadai's output.

use std::path::{Path, PathBuf};

fn parts_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("parts")
}

/// `line` without a trailing `#` comment. A `#` inside a string literal stays; a backslash
/// escapes the next character inside a string.
fn strip_comment(line: &str) -> &str {
    let mut quote: Option<char> = None;
    let mut escaped = false;
    for (i, c) in line.char_indices() {
        match quote {
            Some(_) if escaped => escaped = false,
            Some(_) if c == '\\' => escaped = true,
            Some(q) if c == q => quote = None,
            Some(_) => {}
            None if c == '"' || c == '\'' => quote = Some(c),
            None if c == '#' => return &line[..i],
            None => {}
        }
    }
    line
}

/// Characters of the code in `src`: every non-blank line without its comment, plus a newline.
fn code_chars(src: &str) -> usize {
    src.lines()
        .map(|l| strip_comment(l).trim_end())
        .filter(|l| !l.trim().is_empty())
        .map(|l| l.chars().count() + 1)
        .sum()
}

fn tokens(chars: usize) -> usize {
    chars.div_ceil(4)
}

/// `(part, cadai tokens, build123d tokens)` for every golden part, sorted by name.
fn corpus() -> Vec<(String, usize, usize)> {
    let mut rows = Vec::new();
    for entry in std::fs::read_dir(parts_dir()).expect("read evals/parts") {
        let dir = entry.unwrap().path();
        if !dir.is_dir() {
            continue;
        }
        let name = dir.file_name().unwrap().to_string_lossy().into_owned();
        let read = |f: &str| {
            std::fs::read_to_string(dir.join(f))
                .unwrap_or_else(|e| panic!("part {name}: {f} is missing ({e})"))
        };
        let cad = tokens(code_chars(&read("model.cad")));
        let py = tokens(code_chars(&read("oracle.py")));
        rows.push((name, cad, py));
    }
    rows.sort();
    rows
}

#[test]
fn comment_stripping_keeps_hashes_in_strings() {
    assert_eq!(strip_comment("a = 1  # note"), "a = 1  ");
    assert_eq!(
        strip_comment("f = b.faces(\"#Z\")  # top"),
        "f = b.faces(\"#Z\")  "
    );
    assert_eq!(strip_comment("# only a comment"), "");
    assert_eq!(strip_comment(r##"s = "a\"#b"  # c"##), r##"s = "a\"#b"  "##);
    assert_eq!(strip_comment(r"s = 'a\\'  # c"), r"s = 'a\\'  ");
    assert_eq!(code_chars("# c\n\nx = 1 # y\n  \n"), "x = 1".len() + 1);
}

#[test]
fn corpus_has_both_languages_for_every_part() {
    let rows = corpus();
    assert!(rows.len() >= 20, "corpus has only {} parts", rows.len());
    for (name, cad, py) in &rows {
        assert!(
            *cad > 0 && *py > 0,
            "part {name}: empty model.cad or oracle.py"
        );
    }
}

#[test]
fn cadai_corpus_is_at_most_0_8_of_build123d() {
    let rows = corpus();
    let cad: usize = rows.iter().map(|r| r.1).sum();
    let py: usize = rows.iter().map(|r| r.2).sum();
    let mut table = String::from("| part | cadai | build123d | ratio |\n|---|---|---|---|\n");
    for (name, c, p) in &rows {
        table.push_str(&format!(
            "| {name} | {c} | {p} | {:.2} |\n",
            *c as f64 / *p as f64
        ));
    }
    let ratio = cad as f64 / py as f64;
    table.push_str(&format!("| total | {cad} | {py} | {ratio:.3} |\n"));
    println!("{table}");
    assert!(
        cad * 10 <= py * 8,
        "cadai corpus {cad} tokens > 0.8 × build123d {py} tokens (ratio {ratio:.3}):\n{table}"
    );
}
