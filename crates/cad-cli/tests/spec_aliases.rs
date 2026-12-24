//! T260: `cad spec` resolves every alias that the reference lists after a function signature
//! (`union(a, b) [fuse, add, join]`), and `math` names the Numbers section.
//!
//! Provenance of expected values: the acceptance criteria of T260 and the reference text
//! `grammar/cad.ebnf` (the alias lists and the `Numbers:` section are read from it).

use std::path::Path;
use std::process::{Command, Output};

fn cad(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_cad"))
        .args(args)
        .output()
        .expect("run cad")
}

fn text(b: &[u8]) -> String {
    String::from_utf8_lossy(b).into_owned()
}

fn spec(topics: &[&str]) -> String {
    let mut args = vec!["spec"];
    args.extend_from_slice(topics);
    let o = cad(&args);
    assert!(
        o.status.success(),
        "cad spec {topics:?}: {}",
        text(&o.stderr)
    );
    text(&o.stdout)
}

fn is_ident(s: &str) -> bool {
    s.starts_with(|c: char| c.is_ascii_lowercase() || c == '_')
        && s.chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
}

/// Aliases of the built-ins part of the reference: names in a `[a, b]` list that follows a
/// function signature (after `)` and spaces) or starts a continuation line of one, and is
/// followed by a space or the line end. Optional arguments (`, [depth]`, `[x], [y])`) and
/// point lists (`[radius, 0, 0]`) are not alias lists.
fn reference_aliases() -> Vec<String> {
    let full = std::fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../grammar/cad.ebnf"),
    )
    .unwrap();
    let builtins = &full[full.find("(* Built-ins").expect("built-ins part")..];
    let mut aliases = Vec::new();
    for line in builtins.lines() {
        for (i, _) in line.match_indices('[') {
            let before = &line[..i];
            if !(before.is_empty() || before.ends_with(' ')) {
                continue;
            }
            let lead = before.trim_end();
            if !(lead.is_empty() || lead.ends_with(')')) {
                continue;
            }
            let Some(close) = line[i..].find(']') else {
                continue;
            };
            let after = &line[i + close + 1..];
            if !(after.is_empty() || after.starts_with(' ')) {
                continue;
            }
            let items: Vec<&str> = line[i + 1..i + close].split(", ").collect();
            if items.iter().all(|a| is_ident(a)) {
                aliases.extend(items.iter().map(|a| a.to_string()));
            }
        }
    }
    aliases
}

#[test]
fn boolean_aliases_print_the_booleans_entry() {
    for alias in [
        "intersect",
        "common",
        "fuse",
        "add",
        "join",
        "cut",
        "subtract",
        "sub",
        "minus",
    ] {
        let out = spec(&[alias]);
        assert!(
            out.contains("intersection(a, b)"),
            "cad spec {alias} lacks `intersection(a, b)`:\n{out}"
        );
    }
}

#[test]
fn every_listed_alias_resolves() {
    let aliases = reference_aliases();
    // The reference lists these (lines `box(...) [cube, cuboid]`, `union(a, b) [fuse, ...]`).
    for known in [
        "cube",
        "fuse",
        "intersect",
        "minus",
        "circular_pattern",
        "drill",
    ] {
        assert!(
            aliases.iter().any(|a| a == known),
            "the alias reader missed `{known}`: {aliases:?}"
        );
    }
    for not_alias in ["depth", "x_dir", "csk_diameter", "csk_angle", "at"] {
        assert!(
            !aliases.iter().any(|a| a == not_alias),
            "the alias reader took the optional argument `{not_alias}`: {aliases:?}"
        );
    }
    let mut failed = Vec::new();
    for alias in &aliases {
        let o = cad(&["spec", alias]);
        let out = text(&o.stdout);
        if !o.status.success() || out.trim().is_empty() || !out.contains(alias.as_str()) {
            failed.push(format!("{alias}: {}", text(&o.stderr).trim()));
        }
    }
    assert!(
        failed.is_empty(),
        "aliases that do not resolve:\n{}",
        failed.join("\n")
    );
}

#[test]
fn math_prints_the_numbers_section() {
    let out = spec(&["math"]);
    assert!(out.contains("sqrt(x)"), "cad spec math:\n{out}");
    assert_eq!(
        out,
        spec(&["numbers"]),
        "cad spec math is the Numbers section"
    );
}

#[test]
fn an_alias_among_several_topics_keeps_the_order() {
    let revolve = spec(&["revolve"]);
    let intersect = spec(&["intersect"]);
    let extrude = spec(&["extrude"]);
    assert_eq!(
        spec(&["revolve", "intersect", "extrude"]),
        format!("{revolve}\n{intersect}\n{extrude}")
    );
}

#[test]
fn unknown_topics_still_fail() {
    let o = cad(&["spec", "nosuch"]);
    assert!(!o.status.success(), "{}", text(&o.stdout));
    assert!(o.stdout.is_empty(), "stdout: {}", text(&o.stdout));
    assert!(
        text(&o.stderr).contains("no reference topic `nosuch`"),
        "{}",
        text(&o.stderr)
    );
    let o = cad(&["spec", "intersect", "nosuch"]);
    assert!(!o.status.success(), "{}", text(&o.stdout));
    assert!(o.stdout.is_empty(), "stdout: {}", text(&o.stdout));
}
