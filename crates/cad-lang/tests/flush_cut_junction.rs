//! T083 acceptance checks: a fillet that runs into a cut face lying on the plane of an
//! outer face names that cause and the fixes that work.
//!
//! Provenance:
//! - Plate 60 × 30 × 10 (x 0..60, y 0..30, z 0..10) joined with a cylinder r15 along Y,
//!   axis through (60, *, 20). The cylinder dips below the plate top: it meets z = 10 at
//!   x = 60 ± sqrt(15² - 10²) = 60 ± sqrt(125). A window box x 30..55, y 10..20 cut up to
//!   z = 10 leaves a ceiling face at z = 10 (facing -Z) under the cylinder, on the plane of
//!   the plate top (facing +Z). At x = 60 - sqrt(125), y = 10 and 20, the convex rim edge on
//!   the plate top continues into the concave ceiling edge: a tangent junction.
//! - Cut top at z = 12 (2 × the radius past the plane), fillet R1 of every edge of the
//!   cut faces: `tests/oracle/flush_cut_raised.py` (build123d, `oracle/measure.py`):
//!   35392.319900784365.
//! - Cut top at z = 10, fillet R1 of the three rim lines on the plate top only:
//!   `tests/oracle/flush_cut_rim.py`: 35533.690594520274.

use cad_kernel::{Kernel, OcctKernel};
use cad_lang::{eval, LangError};

/// The reproducer with the cut top at `top` and the fillet selection `sel`.
fn window(top: f64, sel: &str) -> String {
    format!(
        "plate = box(60, 30, 10)\n\
         boss = cylinder(15, 30).rotate(-90, X).move(60, 0, 20)\n\
         body = plate + boss\n\
         win = body - box(25, 10, 20).move(30, 10, {top} - 20)\n\
         f = win.fillet({sel}, 1)\n"
    )
}

fn all_cut_edges(top: f64) -> String {
    window(top, "win.edges(created_by=win)")
}

fn err(src: &str) -> LangError {
    match eval(&OcctKernel, src) {
        Ok(_) => panic!("expected an error for {src:?}"),
        Err(e) => {
            assert!(!e.hint.trim().is_empty(), "error without a hint: {e}");
            e
        }
    }
}

/// The points written as "tangent junction at (x, y, z)" in `text`.
fn junctions(text: &str) -> Vec<[f64; 3]> {
    let key = "tangent junction at (";
    let mut out = Vec::new();
    let mut rest = text;
    while let Some(i) = rest.find(key) {
        rest = &rest[i + key.len()..];
        let end = rest.find(')').expect("closing parenthesis");
        let v: Vec<f64> = rest[..end]
            .split(',')
            .map(|s| s.trim().parse().expect("number"))
            .collect();
        assert_eq!(v.len(), 3, "a point has 3 coordinates: {text}");
        out.push([v[0], v[1], v[2]]);
    }
    out
}

fn volume_of(src: &str) -> f64 {
    let m = eval(&OcctKernel, src).unwrap_or_else(|e| panic!("{e}"));
    assert!(OcctKernel.is_valid(m.result()).unwrap());
    OcctKernel.volume(m.result()).unwrap()
}

#[test]
fn fillet_into_a_flush_cut_names_the_cause_and_the_fixes() {
    let e = err(&all_cut_edges(10.0));
    // `fillet` starts at column 9 of line 5 (counted with awk).
    assert_eq!((e.line, e.col), (5, 9), "{e}");
    let found = junctions(&e.message);
    assert!(!found.is_empty(), "names the tangent junction: {e}");
    let x = 60.0 - 125f64.sqrt();
    for p in &found {
        let near = [10.0, 20.0].iter().any(|&y| {
            (p[0] - x).abs() <= 0.01 && (p[1] - y).abs() <= 0.01 && (p[2] - 10.0).abs() <= 0.01
        });
        assert!(near, "junction {p:?} is not at ({x}, 10|20, 10): {e}");
    }
    assert!(e.message.contains("same plane"), "names the cause: {e}");
    let hint = e.hint.to_lowercase();
    assert!(!hint.contains("hull"), "no hull advice: {e}");
    assert!(
        hint.contains("twice"),
        "names the cut ending past the plane: {e}"
    );
    assert!(
        hint.contains("outer face"),
        "names the outer-face edges: {e}"
    );
}

#[test]
fn the_cut_ended_past_the_plane_fillets_like_the_oracle() {
    let v = volume_of(&all_cut_edges(12.0));
    let oracle = 35392.319900784365;
    assert!((v - oracle).abs() <= 1e-6 * oracle, "{v} vs {oracle}");
}

#[test]
fn the_rim_on_the_outer_face_fillets_like_the_oracle() {
    let v = volume_of(&window(
        10.0,
        "win.edges(created_by=win, min_z=9.9, max_x=45)",
    ));
    let oracle = 35533.690594520274;
    assert!((v - oracle).abs() <= 1e-6 * oracle, "{v} vs {oracle}");
}

#[test]
fn spec_and_skill_name_the_flush_cut() {
    let spec = include_str!("../../../grammar/cad.ebnf");
    assert!(
        spec.contains("same plane"),
        "grammar/cad.ebnf does not name a cut face on the same plane"
    );
    let skill = include_str!("../../../skills/cadai-modeling/SKILL.md");
    assert!(
        skill.contains("same plane"),
        "the modeling skill does not name a cut face on the same plane"
    );
}
