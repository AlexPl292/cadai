//! T066 acceptance checks: selections combine with `+` (union), `-` (difference) and `&`
//! (intersection).
//!
//! Provenance:
//! - Box 20 × 20 × 10 at the origin: 12 edges (4 at z = 10, 4 at z = 0, 4 vertical), 6 faces.
//!   `">X"` edges: the 4 edges at x = 20 (2 vertical, 1 at z = 10, 1 at z = 0).
//! - Fillet r = 1 of the 8 horizontal edges: build123d
//!   `fillet(b.edges() - b.edges().filter_by(Axis.Z), 1)` on `Box(20, 20, 10)` (aligned MIN),
//!   volume 3966.4306688196 (GProp eps 1e-6 / 1e-9 / 1e-11 agree to 3e-11). Analytic cross-
//!   check: each mitred rim removes A · (centroid path), A = (1 − π/4) r², centroid inset
//!   d = r (10 − 3π) / (12 − 3π); 4000 − 2 A (80 − 8 d) = 3966.43067.
//! - Shell 2 with the top and bottom faces open: a square tube, 20·20·10 − 16·16·10 = 1440.

use cad_core::select::{Entity, Selection};
use cad_kernel::{Kernel, OcctKernel, OcctShape};
use cad_lang::{eval, LangError, Model};

const BOX: &str = "b = box(20, 20, 10)\n";

fn ok(src: &str) -> Model<OcctShape> {
    match eval(&OcctKernel, src) {
        Ok(m) => m,
        Err(e) => panic!("expected success for {src:?}, got: {e}"),
    }
}

fn sel(expr: &str) -> Selection {
    let src = format!("{BOX}sel = {expr}\n");
    ok(&src)
        .selection("sel")
        .unwrap_or_else(|| panic!("no selection `sel` in {src:?}"))
        .clone()
}

fn volume(src: &str) -> f64 {
    OcctKernel.volume(ok(src).result()).unwrap()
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

/// build123d oracle, see the header.
const FILLET_8_EDGES_V: f64 = 3966.4306688196;

#[test]
fn difference_drops_the_vertical_edges() {
    let s = sel("b.edges() - b.edges(\"|Z\")");
    assert_eq!(s.entity, Entity::Edge);
    assert_eq!(s.items.len(), 8, "{s:?}");
    let vertical = sel("b.edges(\"|Z\")");
    for i in &vertical.indices {
        assert!(!s.indices.contains(i), "vertical edge {i} kept: {s:?}");
    }
}

#[test]
fn fillet_of_a_difference_matches_the_oracle() {
    for line in [
        "r = b.fillet(b.edges() - b.edges(\"|Z\"), 1)",
        "r = (b.edges() - b.edges(\"|Z\")).fillet(1)",
    ] {
        let v = volume(&format!("{BOX}{line}\n"));
        assert!(close(v, FILLET_8_EDGES_V), "{line}: {v}");
    }
}

#[test]
fn union_of_top_and_bottom_edges() {
    assert_eq!(sel("b.edges(\">Z\") + b.edges(\"<Z\")").items.len(), 8);
}

#[test]
fn intersection_of_vertical_and_right_edges() {
    let s = sel("b.edges(\"|Z\") & b.edges(\">X\")");
    assert_eq!(s.items.len(), 2, "{s:?}");
}

#[test]
fn union_has_no_duplicates() {
    assert_eq!(sel("b.edges(\">Z\") + b.edges(\">Z\")").items.len(), 4);
    // ">Z" and ">X" share the edge at x = 20, z = 10.
    assert_eq!(sel("b.edges(\">Z\") + b.edges(\">X\")").items.len(), 7);
}

#[test]
fn single_edge_combines_like_a_selection() {
    let s = sel("b.edges(\">Z\") - b.edge(\">Z\", \">X\")");
    assert_eq!(s.items.len(), 3, "{s:?}");
}

#[test]
fn face_union_opens_a_tube_in_shell() {
    let v = volume(&format!(
        "{BOX}t = b.shell(b.faces(\">Z\") + b.faces(\"<Z\"), 2)\n"
    ));
    assert!(close(v, 20.0 * 20.0 * 10.0 - 16.0 * 16.0 * 10.0), "{v}");
}

#[test]
fn selections_of_different_parts_are_an_error_at_the_operator() {
    // Column of `-` in line 3: `awk 'NR==3 {print index($0, "-")}'` gives 17.
    let e = err("a = box(20, 20, 10)\n\
                 c = box(5, 5, 5)\n\
                 sel = a.edges() - c.edges()\n");
    assert_eq!((e.line, e.col), (3, 17), "{e}");
    assert!(e.message.contains("different parts"), "{e}");
    assert!(
        e.message.contains("`a`") && e.message.contains("`c`"),
        "{e}"
    );
}

#[test]
fn edges_with_faces_is_an_error_at_the_operator() {
    // `sel = b.edges() + b.faces(">Z")`: `+` at column 17.
    let e = err(&format!("{BOX}sel = b.edges() + b.faces(\">Z\")\n"));
    assert_eq!((e.line, e.col), (2, 17), "{e}");
    assert!(
        e.message.contains("edges") && e.message.contains("faces"),
        "{e}"
    );
    assert!(!e.message.contains("cannot combine"), "{e}");
}

#[test]
fn empty_difference_is_an_error_at_the_operator() {
    // `sel = b.edges("|Z") - b.edges()`: `-` at column 21.
    let e = err(&format!("{BOX}sel = b.edges(\"|Z\") - b.edges()\n"));
    assert_eq!((e.line, e.col), (2, 21), "{e}");
    assert!(e.message.contains("no edges left after `-`"), "{e}");
}

#[test]
fn empty_intersection_is_an_error_at_the_operator() {
    // `sel = b.faces(">Z") & b.faces("<Z")`: `&` at column 21.
    let e = err(&format!("{BOX}sel = b.faces(\">Z\") & b.faces(\"<Z\")\n"));
    assert_eq!((e.line, e.col), (2, 21), "{e}");
    assert!(e.message.contains("no faces"), "{e}");
}

#[test]
fn selection_does_not_mix_with_numbers() {
    let e = err(&format!("{BOX}sel = b.edges() * 2\n"));
    assert_eq!(e.line, 2, "{e}");
}
