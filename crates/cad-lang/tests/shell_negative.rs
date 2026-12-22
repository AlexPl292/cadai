//! T209 acceptance checks: `shell` with a negative thickness builds the inward wall of
//! thickness |t| and says so in one result note.
//!
//! Provenance of expected values (analytic): box 60 × 40 × 25 with its vertical edges rounded
//! R5, wall 2, top open. Outer prism (60·40 − (4 − π)·5²)·25 minus inner prism
//! (56·36 − (4 − π)·3²)·23 = 11960 + 418π = 13273.185729...; the walls grow inward, so the
//! bounding box stays 60 × 40 × 25.
//!
//! The language cannot write NaN or an infinite number: `shell_rejects_bad_thickness` in
//! `crates/cad-kernel/tests/shell.rs` checks both on the kernel. Zero: `shell_hole.rs`.

use std::f64::consts::PI;

use cad_kernel::{Kernel, OcctKernel, OcctShape};
use cad_lang::{eval, LangError, Model, Session};

const OUTER: &str = "outer = box(60, 40, 25).edges(\"|Z\").fillet(5)\n";

fn ok(src: &str) -> Model<OcctShape> {
    match eval(&OcctKernel, src) {
        Ok(m) => m,
        Err(e) => panic!("expected success for {src:?}, got: {e}"),
    }
}

fn err(src: &str) -> LangError {
    match eval(&OcctKernel, src) {
        Ok(_) => panic!("expected an error for {src:?}"),
        Err(e) => e,
    }
}

/// The notes on the direction of the wall.
fn wall_notes(m: &Model<OcctShape>) -> Vec<&String> {
    m.notes.iter().filter(|n| n.contains("inward")).collect()
}

#[test]
fn a_negative_thickness_builds_the_inward_wall_in_every_form() {
    let want = (60.0 * 40.0 - (4.0 - PI) * 25.0) * 25.0 - (56.0 * 36.0 - (4.0 - PI) * 9.0) * 23.0;
    assert!((want - 13273.185729200535).abs() < 1e-6, "formula {want}");
    for (line, negative) in [
        ("result = outer.shell(outer.faces(\">Z\"), 2)", false),
        ("result = outer.shell(outer.faces(\">Z\"), -2)", true),
        ("result = shell(outer, outer.faces(\">Z\"), -2)", true),
        (
            "result = outer.shell(outer.faces(\">Z\"), thickness=-2)",
            true,
        ),
        ("result = outer.faces(\">Z\").shell(-2)", true),
    ] {
        let m = ok(&format!("{OUTER}{line}\n"));
        let got = OcctKernel.metrics(m.result()).unwrap();
        assert!(got.valid, "{line}");
        assert_eq!(got.solids, 1, "{line}");
        assert!(
            (got.volume - want).abs() <= 1e-6 * want,
            "{line}: volume {}, expected {want}",
            got.volume
        );
        for (i, size) in [60.0, 40.0, 25.0].into_iter().enumerate() {
            assert!(
                got.bbox.min[i].abs() < 1e-5 && (got.bbox.max[i] - size).abs() < 1e-5,
                "{line}: bbox {:?}..{:?}",
                got.bbox.min,
                got.bbox.max
            );
        }
        assert_eq!(
            wall_notes(&m).len(),
            usize::from(negative),
            "{line}: {:?}",
            m.notes
        );
    }
}

#[test]
fn the_note_names_the_statement_the_thickness_and_the_rule() {
    let m = ok(&format!(
        "{OUTER}cup = outer.shell(outer.faces(\">Z\"), -2.5)\nresult = cup\n"
    ));
    let notes = wall_notes(&m);
    assert_eq!(notes.len(), 1, "{:?}", m.notes);
    let note = notes[0];
    assert!(note.starts_with("line 2:"), "{note}");
    for part in ["`cup`", "inward with thickness 2.5", "positive"] {
        assert!(note.contains(part), "no {part:?} in: {note}");
    }
    assert!(!note.contains('\n'), "{note}");
}

#[test]
fn the_observation_shows_the_note() {
    let k = OcctKernel;
    let mut s = Session::new(&k);
    let obs = s
        .eval(&format!(
            "{OUTER}result = outer.shell(outer.faces(\">Z\"), -2)\n"
        ))
        .unwrap_or_else(|e| panic!("{e}"));
    let lines: Vec<&str> = obs
        .lines()
        .filter(|l| l.starts_with("note: ") && l.contains("inward with thickness 2"))
        .collect();
    assert_eq!(lines.len(), 1, "{obs}");
}

/// Walls of 30 meet in a part 40 wide.
#[test]
fn a_negative_thickness_that_fails_gives_the_error_of_the_positive_one() {
    let with = |t: &str| {
        err(&format!(
            "{OUTER}result = outer.shell(outer.faces(\">Z\"), {t})\n"
        ))
        .to_string()
    };
    assert_eq!(with("-30"), with("30"));
}

#[test]
fn spec_and_skill_state_that_the_sign_is_ignored() {
    let line = |text: &str, start: &str| {
        let at = text
            .find(start)
            .unwrap_or_else(|| panic!("no {start:?} in the text"));
        text[at..].lines().take(3).collect::<Vec<_>>().join(" ")
    };
    let spec = line(
        include_str!("../../../grammar/cad.ebnf"),
        "shell(part, faces, thickness)",
    );
    let skill = include_str!("../../../skills/cadai-modeling/SKILL.md")
        .lines()
        .find(|l| l.contains("`shell(faces, t)`"))
        .expect("a skill line for `shell`")
        .to_string();
    for text in [spec, skill] {
        assert!(text.contains("inward"), "{text}");
        assert!(text.contains("sign ignored"), "{text}");
    }
}
