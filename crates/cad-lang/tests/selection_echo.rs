//! T142 acceptance checks: the observation echoes what each selection picked.
//!
//! Provenance of expected values: analytic.
//! - `box(40, 20, 10)`: its 4 edges along Z lie at x ∈ {0, 40}, y ∈ {0, 20} and run
//!   z 0..10, so their bbox is x 0..40 y 0..20 z 0..10. Its 4 top edges (`>Z`) lie at z = 10.
//!   Its top face (`>Z`) is 1 face at z = 10.
//! - `rect(40, 20).fillet2d(5).extrude(10)`: the top outline is 4 lines and 4 quarter arcs,
//!   each tangent to its neighbours (a closed G1 loop of 8 edges). The edge `>Z`, `>Y` is the
//!   line at y = 20 (the arc centres of mass lie below y = 20). A fillet of it runs on along
//!   the whole loop: 1 picked edge, 7 added by tangent propagation; the loop spans
//!   x 0..40 y 0..20 at z = 10.
//! - Token estimate: the conservative estimator of `session.rs` (punctuation char = 1 token,
//!   letter run = ceil(len/4), digit run = ceil(len/3)). Budget per selection line: 30 tokens;
//!   the whole observation stays within the 150 tokens of the golden-part budget.

use cad_kernel::OcctKernel;
use cad_lang::Session;

const BOX: &str = "b = box(40, 20, 10)\n";
const ROUNDED: &str = "p = rect(40, 20).fillet2d(5).extrude(10)\n";

fn tokens(text: &str) -> usize {
    let mut n = 0;
    let chars: Vec<char> = text.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        if c.is_whitespace() {
            i += 1;
        } else if c.is_alphabetic() || c == '_' {
            let start = i;
            while i < chars.len() && (chars[i].is_alphabetic() || chars[i] == '_') {
                i += 1;
            }
            n += (i - start).div_ceil(4);
        } else if c.is_ascii_digit() {
            let start = i;
            while i < chars.len() && chars[i].is_ascii_digit() {
                i += 1;
            }
            n += (i - start).div_ceil(3);
        } else {
            n += 1;
            i += 1;
        }
    }
    n
}

fn observe(src: &str) -> String {
    let k = OcctKernel;
    let mut s = Session::new(&k);
    s.eval(src)
        .unwrap_or_else(|e| panic!("expected success for {src:?}, got: {e}"))
}

/// The selection echo line of statement `stmt`.
fn echo<'a>(obs: &'a str, stmt: &str) -> &'a str {
    let tag = format!("`{stmt}`");
    obs.lines()
        .find(|l| l.starts_with("select ") && l.contains(&tag))
        .unwrap_or_else(|| panic!("no selection line for {tag} in:\n{obs}"))
}

fn mentions(text: &str, words: &[&str]) {
    for w in words {
        assert!(text.contains(w), "`{w}` missing in:\n{text}");
    }
}

#[test]
fn fillet_of_the_vertical_box_edges_echoes_four_edges() {
    let obs = observe(&format!("{BOX}r = b.fillet(b.edges(\"|Z\"), 2)\n"));
    let line = echo(&obs, "r");
    mentions(
        line,
        &["fillet", "4 edges", "x 0..40", "y 0..20", "z 0..10"],
    );
    assert!(!line.contains("tangent"), "no edge is added:\n{line}");
}

#[test]
fn a_flat_axis_prints_as_one_value() {
    let obs = observe(&format!("{BOX}r = b.chamfer(b.edges(\">Z\"), 1)\n"));
    let line = echo(&obs, "r");
    mentions(line, &["chamfer", "4 edges", "z=10", "x 0..40", "y 0..20"]);
}

#[test]
fn a_tangent_chain_shows_the_added_edges() {
    let obs = observe(&format!(
        "{ROUNDED}r = p.fillet(p.edge(\">Z\", \">Y\"), 1)\n"
    ));
    let line = echo(&obs, "r");
    mentions(
        line,
        &["1 edge", "+7 tangent", "x 0..40", "y 0..20", "z=10"],
    );
}

#[test]
fn a_face_selection_is_echoed() {
    let obs = observe(&format!("{BOX}r = b.shell(b.faces(\">Z\"), 2)\n"));
    let line = echo(&obs, "r");
    mentions(line, &["shell", "1 face", "z=10", "x 0..40", "y 0..20"]);
}

#[test]
fn an_unnamed_feature_is_echoed_by_its_result_name() {
    let obs = observe(&format!("{BOX}result = b.fillet(b.edges(\"|Z\"), 2)\n"));
    mentions(echo(&obs, "result"), &["4 edges"]);
}

#[test]
fn an_empty_selection_is_an_error_that_names_the_candidates() {
    // Regression guard: the selector already rejects an empty selection.
    let k = OcctKernel;
    let mut s = Session::new(&k);
    let e = s
        .eval(&format!(
            "{BOX}r = b.fillet(b.edges(\"|Z\", min_z=20), 2)\n"
        ))
        .expect_err("no edge has z >= 20");
    mentions(&e.to_string(), &["no edges match", "4 edges"]);
}

// ---- budget --------------------------------------------------------------------------------

#[test]
fn one_selection_line_fits_its_budget() {
    let srcs = [
        format!("{BOX}r = b.fillet(b.edges(), 1)\n"),
        format!("{ROUNDED}r = p.fillet(p.edge(\">Z\", \">Y\"), 1)\n"),
        "p = box(400, 20, 5) - cylinder(2, 5).move(10, 10, 0) - cylinder(2, 5).move(30, 10, 0)\n\
         r = p.chamfer(p.edges(\"%CIRCLE\"), 0.5)\n"
            .to_string(),
    ];
    for src in &srcs {
        let obs = observe(src);
        let line = echo(&obs, "r");
        assert!(tokens(line) <= 30, "{} tokens:\n{line}", tokens(line));
    }
}

/// T238: a `full_round` of the 4 window ends (x = 26, 46, 54, 74; y 12..18; z 0..10) is one
/// statement: one echo line and one feature.
#[test]
fn multi_face_full_round_is_echoed_and_listed_once() {
    let obs = observe(
        "b = box(100, 30, 10)\n\
         w = group([box(20, 6, 10).move(26, 12, 0), box(20, 6, 10).move(54, 12, 0)])\n\
         p = b - w\n\
         r = p.faces(\"|X\", created_by=w).full_round()\n",
    );
    let lines: Vec<&str> = obs
        .lines()
        .filter(|l| l.starts_with("select ") && l.contains("`r`"))
        .collect();
    assert_eq!(lines.len(), 1, "{obs}");
    mentions(lines[0], &["full_round", "4 faces", "x 26..74", "y 12..18"]);
    let features = obs
        .lines()
        .find(|l| l.starts_with("features:"))
        .unwrap_or_else(|| panic!("no features line in:\n{obs}"));
    let named_r = features
        .trim_start_matches("features:")
        .split(',')
        .filter(|f| f.split_whitespace().next() == Some("r"))
        .count();
    assert_eq!(named_r, 1, "{features}");
}

#[test]
fn many_selections_keep_the_observation_in_budget() {
    // Six independent selection features of one box; the last one is the result.
    let mut src = String::from(BOX);
    for (i, sel) in ["|Z", ">Z", "<Z", "|X", "|Y"].iter().enumerate() {
        src.push_str(&format!("f{i} = b.fillet(b.edges(\"{sel}\"), 1)\n"));
    }
    src.push_str("result = b.chamfer(b.edges(\">X\"), 0.5)\n");
    let obs = observe(&src);
    assert!(tokens(&obs) <= 150, "{} tokens:\n{obs}", tokens(&obs));
    let lines = obs.lines().filter(|l| l.starts_with("select ")).count();
    assert!(lines >= 1, "the latest selection is echoed:\n{obs}");
    mentions(echo(&obs, "result"), &["chamfer"]);
}

// ---- review checks ------------------------------------------------------------------------

/// A plate with 30 holes: its observation alone nearly fills the 150-token budget.
fn holes(count: usize) -> String {
    let mut src = String::from("p0 = box(400, 20, 5)\n");
    for i in 1..=count {
        src.push_str(&format!(
            "p{i} = p{} - cylinder(r=2, h=5).move({}, 10, 0)\n",
            i - 1,
            i * 12
        ));
    }
    src
}

#[test]
fn the_newest_selection_is_echoed_when_the_observation_is_full() {
    // Failed `expect` lines take the rest of the budget.
    let obs = observe(&format!(
        "{}r = p30.fillet(p30.edges(\"|Z\", type=\"line\"), 0.5)\n\
         expect(r, volume=1, area=1, bbox=[1, 1, 1])\n",
        holes(30)
    ));
    mentions(echo(&obs, "r"), &["fillet", "4 edges"]);
}

#[test]
fn draft_outline_and_full_round_selections_are_echoed() {
    // `#Z` of the box: its 4 side faces, x 0..40 y 0..20 z 0..10.
    let obs = observe(&format!("{BOX}r = b.faces(\"#Z\").draft(5, XY)\n"));
    mentions(
        echo(&obs, "r"),
        &["draft", "4 faces", "x 0..40", "y 0..20", "z 0..10"],
    );
    // T270: the side walls lean in going up (analytic, angle 5 about z = 0).
    mentions(echo(&obs, "r"), &["open toward +Z", "volume -"]);
    // The top face of the box, at z = 10.
    let obs = observe(&format!("{BOX}r = extrude(b.face(\">Z\").outline(), 5)\n"));
    mentions(echo(&obs, "r"), &["outline", "1 face", "z=10"]);
    // The top face of a 40 × 4 × 10 rib, at z = 10.
    let obs = observe("b = box(40, 4, 10)\nr = b.face(\">Z\").full_round()\n");
    mentions(
        echo(&obs, "r"),
        &["full_round", "1 face", "x 0..40", "y 0..4", "z=10"],
    );
}
