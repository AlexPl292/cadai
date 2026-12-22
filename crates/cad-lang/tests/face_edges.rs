//! T218 acceptance checks: `edges(...)` and `edge(...)` on a selection of faces pick from the
//! edges of these faces.
//!
//! Provenance of expected values: analytic.
//! - Box 40 × 30 × 10 at the origin: 12 edges, 4 around each face, one shared by two faces
//!   that meet. Top face: 2 edges along X, 2 along Y. Face `>X`: 2 along Z, 2 along Y.
//! - Chamfer 1 of the 4 top edges: 12000 − ∫₀¹ (40·30 − (40−2t)(30−2t)) dt
//!   = 12000 − (70 − 4/3).
//! - Chamfer 1 of 2 vertical edges: 12000 − 2·(1/2)·10. Fillet 2 of them:
//!   12000 − 2·(1 − π/4)·4·10.
//! - Plate 40 × 20 × 5 with two through holes: the top face has 4 lines and 2 rims. A hole
//!   wall has 2 rims and 1 seam line (`crates/cad-kernel/tests/topology.rs`; build123d gives
//!   3 edges for the wall of `Cylinder(3, 5)` too).
//! - Step body: 40 × 30 × 10 plus 10 × 30 × 20 at the origin. The face at z = 10 has 4 edges:
//!   the inner corner at x = 10 and 3 outer edges.
//!
//! Columns: `awk '{print index($0, "edges(")}'` on the statement.

use std::f64::consts::PI;

use cad_core::select::{Entity, Selection};
use cad_kernel::{GeomKind, Kernel, OcctKernel, OcctShape};
use cad_lang::{eval, LangError, Model};

const BOX: &str = "b = box(40, 30, 10)\n";

const PLATE: &str = "b = box(40, 20, 5) - cylinder(3, 5).move(10, 10, 0) \
                     - cylinder(2, 5).move(30, 10, 0)\n";

const STEP: &str = "b = box(40, 30, 10) + box(10, 30, 20)\n";

fn ok(src: &str) -> Model<OcctShape> {
    match eval(&OcctKernel, src) {
        Ok(m) => m,
        Err(e) => panic!("expected success for {src:?}, got: {e}"),
    }
}

fn sel(part: &str, expr: &str) -> Selection {
    let src = format!("{part}sel = {expr}\n");
    let s = ok(&src)
        .selection("sel")
        .unwrap_or_else(|| panic!("no selection `sel` in {src:?}"))
        .clone();
    let mut unique = s.indices.clone();
    unique.sort_unstable();
    unique.dedup();
    assert_eq!(unique.len(), s.indices.len(), "{expr}: an item twice");
    assert_eq!(s.items.len(), s.indices.len(), "{expr}");
    s
}

/// The edges that `expr` picks on `part`.
fn edges(part: &str, expr: &str) -> Selection {
    let s = sel(part, expr);
    assert_eq!(s.entity, Entity::Edge, "{expr}");
    // The indices count in the part's edge list, whatever the faces were.
    let all = sel(part, "b.edges()");
    for (i, item) in s.indices.iter().zip(&s.items) {
        assert_eq!(&all.items[*i], item, "{expr}: index {i}");
    }
    s
}

/// The error of `sel = <expr>` on line 2, after the one-line `part`.
fn err(part: &str, expr: &str) -> LangError {
    let src = format!("{part}sel = {expr}\n");
    match eval(&OcctKernel, &src) {
        Ok(_) => panic!("expected an error for {src:?}"),
        Err(e) => {
            assert!(!e.hint.trim().is_empty(), "error without a hint: {e}");
            e
        }
    }
}

fn assert_volume(src: &str, want: f64) {
    let v = OcctKernel.volume(ok(src).result()).unwrap();
    assert!((v - want).abs() <= 1e-6 * want, "{src}: {v}, want {want}");
}

#[test]
fn chamfer_of_the_edges_around_the_top_face() {
    let want = 12000.0 - (70.0 - 4.0 / 3.0);
    for line in [
        "result = b.face(\">Z\").edges().chamfer(1)",
        "result = chamfer(b.face(\">Z\").edges(), 1)",
        "result = b.chamfer(b.face(\">Z\").edges(), 1)",
        "result = chamfer(edges(face(b, \">Z\")), 1)",
        "top = b.face(\">Z\")\nrim = top.edges()\nresult = rim.chamfer(1)",
    ] {
        assert_volume(&format!("{BOX}{line}\n"), want);
    }
}

#[test]
fn filters_apply_to_the_edges_of_the_face() {
    assert_volume(
        &format!("{BOX}result = b.face(\">X\").edges(\"|Z\").chamfer(1)\n"),
        11990.0,
    );
    let round = 12000.0 - 2.0 * (1.0 - PI / 4.0) * 4.0 * 10.0;
    for line in [
        "result = b.face(\">X\").edges(\"|Z\").fillet(2)",
        "result = b.fillet(b.face(\">X\").edges(\"|Z\"), 2)",
        "result = fillet(b.face(\">X\").edges(\"|Z\"), 2)",
    ] {
        assert_volume(&format!("{BOX}{line}\n"), round);
    }
    assert_eq!(
        edges(BOX, "b.face(\">Z\").edges(min_length=35)")
            .items
            .len(),
        2
    );
    assert_eq!(
        edges(BOX, "edges(b.face(\">Z\"), \"|X\")").items.len(),
        2,
        "function form"
    );
}

#[test]
fn max_fillet_takes_the_edges_of_a_face() {
    // The same two edges picked from the part give the reference radius.
    let radius = |expr: &str| {
        let src = format!("{BOX}r = {expr}\nresult = box(r, 1, 1)\n");
        OcctKernel.volume(ok(&src).result()).unwrap()
    };
    let want = radius("b.edges(\"|Z\", \">X\").max_fillet()");
    for expr in [
        "b.face(\">X\").edges(\"|Z\").max_fillet()",
        "max_fillet(b.face(\">X\").edges(\"|Z\"))",
    ] {
        let r = radius(expr);
        assert!((r - want).abs() < 1e-9, "{expr}: {r}, want {want}");
    }
}

#[test]
fn several_faces_give_a_shared_edge_once() {
    assert_eq!(edges(BOX, "b.faces().edges()").items.len(), 12);
    // Top and right face: 4 + 4 − 1 shared.
    let two = "(b.faces(\">Z\") + b.faces(\">X\")).edges()";
    assert_eq!(edges(BOX, two).items.len(), 7);
    // Two faces that do not meet.
    assert_eq!(edges(BOX, "b.faces(\"|Z\").edges()").items.len(), 8);
}

#[test]
fn inner_loops_are_part_of_the_boundary() {
    let top = edges(PLATE, "b.face(\">Z\").edges()");
    let count = |k: GeomKind| top.items.iter().filter(|i| i.kind == k).count();
    assert_eq!((count(GeomKind::Line), count(GeomKind::Circle)), (4, 2));
    assert!(
        top.items.iter().all(|i| (i.center[2] - 5.0).abs() < 1e-9),
        "{top:?}"
    );
    let rim = edges(PLATE, "b.face(\">Z\").edges(\"%CIRCLE\", radius=3)");
    assert_eq!(rim.items.len(), 1, "{rim:?}");
    let wall = edges(PLATE, "b.face(type=\"cylinder\", radius=3).edges()");
    assert_eq!(wall.items.len(), 3, "{wall:?}");
}

#[test]
fn extremes_rank_among_the_edges_of_the_faces() {
    // The part's `>Z` edges are at z = 10; the bottom face has none of them.
    let s = edges(BOX, "b.face(\"<Z\").edges(\">Z\")");
    assert_eq!(s.items.len(), 4, "{s:?}");
    assert!(s.items.iter().all(|i| i.center[2].abs() < 1e-9), "{s:?}");
    let s = edges(BOX, "b.face(\">X\").edges(\">Z\")");
    assert_eq!(s.items.len(), 1, "{s:?}");
    for (got, want) in s.items[0].center.iter().zip([40.0, 15.0, 10.0]) {
        assert!((got - want).abs() < 1e-9, "{s:?}");
    }
}

#[test]
fn corner_kind_belongs_to_the_right_edge() {
    let face = "b.face(\"+Z\", max_z=11)";
    let s = edges(STEP, &format!("{face}.edges(concave=true)"));
    assert_eq!(s.items.len(), 1, "{s:?}");
    for (got, want) in s.items[0].center.iter().zip([10.0, 15.0, 10.0]) {
        assert!((got - want).abs() < 1e-9, "{s:?}");
    }
    let s = edges(STEP, &format!("{face}.edges(convex=true)"));
    assert_eq!(s.items.len(), 3, "{s:?}");
}

#[test]
fn the_result_combines_with_selections_of_the_part() {
    for (expr, want) in [
        ("b.edges() - b.face(\">Z\").edges()", 8),
        ("b.face(\">Z\").edges() + b.face(\"<Z\").edges()", 8),
        ("b.face(\">Z\").edges() + b.edges(\"|Z\")", 8),
        ("b.face(\">Z\").edges() & b.face(\">X\").edges()", 1),
        ("b.face(\">Z\").edges() & b.edges(\"|X\")", 2),
        // The statement of the bench session: all edges but those of two faces.
        (
            "b.edges() - b.face(\">X\").edges() - b.face(\"<Z\").edges()",
            5,
        ),
    ] {
        assert_eq!(edges(BOX, expr).items.len(), want, "{expr}");
    }
}

#[test]
fn edge_gives_exactly_one() {
    let s = edges(BOX, "b.face(\">Z\").edge(\">X\")");
    assert_eq!(s.items.len(), 1, "{s:?}");
    // `sel = b.face(">Z").edge()`: `edge` at column 20.
    let e = err(BOX, "b.face(\">Z\").edge()");
    assert_eq!((e.line, e.col), (2, 20), "{e}");
    assert!(
        e.message
            .contains("expected exactly 1 of the edges, but 4 edges match"),
        "{e}"
    );
}

#[test]
fn no_match_names_the_edge_count_of_the_faces() {
    // `sel = b.face(">Z").edges("|Z")`: `edges` at column 20.
    let e = err(BOX, "b.face(\">Z\").edges(\"|Z\")");
    assert_eq!((e.line, e.col), (2, 20), "{e}");
    assert!(e.message.contains("no edges match"), "{e}");
    assert!(e.message.contains("selected face has 4 edges"), "{e}");
    assert!(e.message.contains("after \"|Z\": 0"), "{e}");
    let e = err(BOX, "b.faces(\"|Z\").edges(\"|Z\")");
    assert!(e.message.contains("2 selected faces have 8 edges"), "{e}");
}

#[test]
fn selecting_again_says_to_use_one_call() {
    for expr in [
        "b.edges(\">Z\").edges(\"|X\")",
        "b.edges(\">Z\").edge(\">X\")",
        "b.edges(\">Z\").faces(\"|X\")",
        "b.edges(\">Z\").face(\">X\")",
        "b.faces(\"|Z\").faces(\">Z\")",
        "b.faces(\"|Z\").face(\">Z\")",
    ] {
        let e = err(BOX, expr);
        assert_eq!(e.line, 2, "{expr}: {e}");
        assert!(e.message.contains("got a selection of"), "{expr}: {e}");
        assert!(e.hint.contains("one call"), "{expr}: {e}");
    }
}
