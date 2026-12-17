//! T006 acceptance checks (language part): `fillet` and `chamfer` on selected edges.
//!
//! Provenance of expected values: analytic (see `crates/cad-kernel/tests/edge_features.rs`).
//! Box 20 × 20 × 10, vertical edges filleted r = 3: V = 3640 + 90π; chamfered d = 2: V = 3920.

use std::f64::consts::PI;

use cad_kernel::{GeomKind, Kernel, OcctKernel, OcctShape};
use cad_lang::{eval, LangError, Model};

fn ok(src: &str) -> Model<OcctShape> {
    match eval(&OcctKernel, src) {
        Ok(m) => m,
        Err(e) => panic!("expected success for {src:?}, got: {e}"),
    }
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

fn close(a: f64, b: f64) -> bool {
    (a - b).abs() <= 1e-6 * b.abs().max(1.0)
}

fn volume(src: &str) -> f64 {
    OcctKernel.volume(ok(src).result()).unwrap()
}

const BLOCK: &str = "b = box(20, 20, 10)\n";

#[test]
fn fillet_forms_give_the_analytic_volume() {
    let want = 3640.0 + 90.0 * PI;
    for line in [
        "r = b.fillet(b.edges(\"|Z\"), 3)",
        "r = fillet(b, b.edges(\"|Z\"), r=3)",
        "r = b.edges(\"|Z\").fillet(3)",
        "r = b.edges(\"|Z\").fillet(radius=3)",
    ] {
        let v = volume(&format!("{BLOCK}{line}\n"));
        assert!(close(v, want), "{line}: volume {v}, want {want}");
    }
}

#[test]
fn chamfer_forms_give_the_analytic_volume() {
    for line in [
        "r = b.chamfer(b.edges(\"|Z\"), 2)",
        "r = chamfer(b, b.edges(\"|Z\"), d=2)",
        "r = b.edges(\"|Z\").chamfer(2)",
    ] {
        let v = volume(&format!("{BLOCK}{line}\n"));
        assert!(close(v, 3920.0), "{line}: volume {v}");
    }
}

#[test]
fn feature_faces_are_selectable_by_statement_name() {
    let m = ok(&format!(
        "{BLOCK}round = b.edges(\"|Z\").fillet(3)\nsel = round.faces(created_by=round)\n"
    ));
    let s = m.selection("sel").expect("selection");
    assert_eq!(s.items.len(), 4);
    assert!(s.items.iter().all(|i| i.kind == GeomKind::Cylinder));

    // The base box faces keep their tag.
    let m = ok(&format!(
        "{BLOCK}round = b.edges(\"|Z\").fillet(3)\nsel = round.faces(created_by=b)\n"
    ));
    assert_eq!(m.selection("sel").unwrap().items.len(), 6);
}

#[test]
fn features_chain_with_other_operations() {
    // Fillet the vertical edges, then chamfer the top outline (lines and arcs).
    let m = ok(&format!(
        "{BLOCK}r = b.edges(\"|Z\").fillet(3)\nc = r.edges(\">Z\").chamfer(1)\n"
    ));
    let metrics = OcctKernel.metrics(m.result()).unwrap();
    assert!(metrics.valid);
    assert!(metrics.volume < 3640.0 + 90.0 * PI);
}

#[test]
fn failed_fillet_names_the_feature_and_the_edges() {
    let e = err("b = box(10, 10, 10)\nround = b.fillet(b.edges(), 6)\n");
    assert_eq!(e.line, 2);
    let text = e.message.to_lowercase();
    assert!(text.contains("fillet"), "{e}");
    assert!(e.message.contains("`round`"), "names the statement: {e}");
    assert!(text.contains("12 edges"), "names the edge count: {e}");
    assert!(text.contains("line"), "describes the edges: {e}");
}

#[test]
fn failed_chamfer_names_the_feature() {
    let e = err("b = box(10, 10, 10)\nbevel = b.edges(\"|Z\").chamfer(11)\n");
    assert_eq!(e.line, 2);
    assert!(e.message.contains("chamfer"), "{e}");
    assert!(e.message.contains("`bevel`"), "{e}");
    assert!(e.message.to_lowercase().contains("4 edges"), "{e}");
}

#[test]
fn face_selection_is_an_error() {
    let e = err(&format!("{BLOCK}r = b.fillet(b.faces(\">Z\"), 1)\n"));
    assert!(e.message.contains("edges"), "{e}");
    assert!(e.hint.contains("edges("), "hint shows edge selection: {e}");
    let e = err(&format!("{BLOCK}r = b.faces(\">Z\").chamfer(1)\n"));
    assert!(e.message.contains("edges"), "{e}");
}

#[test]
fn selection_of_another_part_is_an_error() {
    let e = err(&format!(
        "{BLOCK}c = box(5, 5, 5)\nr = b.fillet(c.edges(\"|Z\"), 1)\n"
    ));
    assert_eq!(e.line, 3);
    assert!(e.message.contains("another shape"), "{e}");
}

#[test]
fn bad_radius_is_an_error() {
    for r in ["0", "-1", "\"big\""] {
        let e = err(&format!("{BLOCK}r = b.edges(\"|Z\").fillet({r})\n"));
        assert_eq!(e.line, 2, "{r}: {e}");
        assert!(e.message.contains("radius"), "{r}: {e}");
    }
    let e = err(&format!("{BLOCK}r = b.fillet(3)\n"));
    assert_eq!(e.line, 2);
    assert!(e.message.contains("radius"), "{e}");
    let e = err(&format!("{BLOCK}r = b.fillet(b, 3)\n"));
    assert!(e.message.contains("edges"), "{e}");
}

// Review checks.

#[test]
fn selection_of_another_part_names_both_parts() {
    let e = err(&format!(
        "{BLOCK}c = box(5, 5, 5)\nr = b.fillet(c.edges(\"|Z\"), 1)\n"
    ));
    assert!(e.message.contains("`c`"), "names the selection's part: {e}");
    assert!(e.message.contains("`b`"), "names the changed part: {e}");
}

#[test]
fn selection_in_the_part_slot_gives_no_misleading_error() {
    // The radius is given, so the error (if any) must not say it is missing.
    let src = format!("{BLOCK}r = fillet(b.edges(\"|Z\"), 3)\n");
    if let Err(e) = eval(&OcctKernel, &src) {
        assert!(!e.message.contains("missing"), "{e}");
    }
    // Two arguments written, so the error must not count four.
    let e = err(&format!("{BLOCK}r = b.edges(\"|Z\").fillet(b, 3)\n"));
    assert!(!e.message.contains("got 4"), "{e}");
}

#[test]
fn failure_advice_is_given_once_and_does_not_conflict() {
    let e = err("b = box(10, 10, 10)\nround = b.fillet(b.edges(), 6)\n");
    let text = format!("{} {}", e.message, e.hint).to_lowercase();
    assert_eq!(text.matches("smaller").count(), 1, "{e}");
    assert!(!text.contains("too small"), "{e}");
}
