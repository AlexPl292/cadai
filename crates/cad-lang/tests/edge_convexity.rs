//! T124 acceptance checks: `edges(concave=true)` / `edges(convex=true)` select sharp edges by
//! the corner they make, and the mixed concave/convex fillet hint uses these keys.
//!
//! Provenance of expected values:
//! - Counts: topology by hand. L-profile prism (6 profile corners): 6 vertical edges, 6 top
//!   and 6 bottom = 18; only the vertical edge at the inner corner (10, 10) is concave; every
//!   other edge is between two faces at an outer 90° corner. Box 10³ with one vertical edge
//!   rounded R2: 12 − 1 = 11 box edges remain, the round adds 2 arcs (top, bottom; convex,
//!   90° between the round and the top/bottom face) and 2 lines where it meets the walls
//!   (tangent: neither set): 15 edges, 13 convex, 0 concave.
//! - Two-stage volume on the T086 reproducer: build123d with the same two edge sets (hub/arm
//!   junction, then the 2 hub/arch splines), oracle/measure.py Gauss-Kronrod
//!   40991.25609273811 (build123d `.volume` 40991.26419830257 agrees to 2e-7); taken from
//!   the T086 checks (`mixed_convexity_loop.rs`).

use std::sync::mpsc;
use std::time::Duration;

use cad_core::select::Selection;
use cad_kernel::{GeomKind, Kernel, Metrics, OcctKernel, OcctShape};
use cad_lang::{eval, LangError, Model};

fn ok(src: &str) -> Model<OcctShape> {
    match eval(&OcctKernel, src) {
        Ok(m) => m,
        Err(e) => panic!("expected success for {src:?}, got: {e}"),
    }
}

fn sel(src: &str) -> Selection {
    ok(src)
        .selection("sel")
        .unwrap_or_else(|| panic!("no selection `sel` in {src:?}"))
        .clone()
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

/// Evaluates in a thread with a time limit.
fn metrics(src: &str) -> Metrics {
    let owned = src.to_string();
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        let out = match eval(&OcctKernel, &owned) {
            Ok(m) => OcctKernel
                .metrics(m.result())
                .map_err(|e| format!("metrics failed: {e}")),
            Err(e) => Err(format!("{e}")),
        };
        let _ = tx.send(out);
    });
    match rx.recv_timeout(Duration::from_secs(60)) {
        Ok(Ok(m)) => m,
        Ok(Err(e)) => panic!("expected success for {src:?}, got: {e}"),
        Err(_) => panic!("{src:?} did not finish in 60 s"),
    }
}

const L: &str = "p = extrude(polygon([[0,0],[20,0],[20,10],[10,10],[10,20],[0,20]]), 5)\n";

const ROUNDED_BOX: &str = "b = box(10, 10, 10)\nr = b.edges(\"|Z\", min_x=9, min_y=9).fillet(2)\n";

#[test]
fn l_prism_has_one_concave_edge() {
    let all = sel(&format!("{L}sel = p.edges()\n"));
    assert_eq!(all.items.len(), 18, "L prism edges");
    let concave = sel(&format!("{L}sel = p.edges(concave=true)\n"));
    assert_eq!(concave.items.len(), 1, "{concave:?}");
    let e = &concave.items[0];
    assert_eq!(e.kind, GeomKind::Line);
    assert!(
        (e.center[0] - 10.0).abs() < 1e-6
            && (e.center[1] - 10.0).abs() < 1e-6
            && (e.center[2] - 2.5).abs() < 1e-6,
        "the inner vertical edge at (10, 10): {e:?}"
    );
    let convex = sel(&format!("{L}sel = p.edges(convex=true)\n"));
    assert_eq!(convex.items.len(), 17);
    assert!(!convex.indices.contains(&concave.indices[0]));
}

#[test]
fn keys_combine_with_other_filters() {
    let s = sel(&format!("{L}sel = p.edges(\"|Z\", convex=true)\n"));
    assert_eq!(s.items.len(), 5, "6 vertical edges, 1 of them concave");
}

#[test]
fn tangent_edges_are_in_neither_set() {
    let all = sel(&format!("{ROUNDED_BOX}sel = r.edges()\n"));
    assert_eq!(all.items.len(), 15, "rounded box edges");
    let convex = sel(&format!("{ROUNDED_BOX}sel = r.edges(convex=true)\n"));
    assert_eq!(convex.items.len(), 13, "{convex:?}");
    let arcs = convex
        .items
        .iter()
        .filter(|i| i.kind == GeomKind::Circle)
        .count();
    assert_eq!(arcs, 2, "both arcs of the round are convex");
    let e = err(&format!("{ROUNDED_BOX}sel = r.edges(concave=true)\n"));
    assert!(e.message.contains("concave"), "{e}");
}

#[test]
fn no_concave_edge_is_a_clear_error() {
    let e = err("b = box(10, 10, 10)\nsel = b.edges(concave=true)\n");
    assert_eq!(e.line, 2, "{e}");
    let m = e.message.to_lowercase();
    assert!(
        m.contains("no concave"),
        "says the part has no concave edges: {e}"
    );
}

#[test]
fn false_value_names_the_other_key() {
    let e = err("b = box(10, 10, 10)\nsel = b.edges(concave=false)\n");
    // `concave=` starts at column 15 of line 2 (awk index of "concave").
    assert_eq!((e.line, e.col), (2, 15), "{e}");
    assert!(e.hint.contains("convex=true"), "names the other key: {e}");
    assert!(
        e.hint.contains("smooth"),
        "says smooth edges are in neither set: {e}"
    );
    let e = err("b = box(10, 10, 10)\nsel = b.edges(convex=false)\n");
    assert!(e.hint.contains("concave=true"), "names the other key: {e}");
}

#[test]
fn non_boolean_value_is_an_error_at_the_argument() {
    let e = err("b = box(10, 10, 10)\nsel = b.edges(convex=1)\n");
    assert_eq!((e.line, e.col), (2, 15), "{e}");
    assert!(e.message.contains("convex"), "{e}");
}

#[test]
fn faces_have_no_convexity() {
    let e = err("b = box(10, 10, 10)\nsel = b.faces(concave=true)\n");
    assert!(e.message.contains("faces"), "{e}");
    assert!(e.message.contains("convex"), "{e}");
}

const YOKE: &str = "xb = 24 - 40 * tan(7)\n\
    outer = polyline([[-xb, 0], [xb, 0], [24, 40], arc([0, 64], [-24, 40]), [-xb, 0]], plane=XZ)\n\
    yt = 10 * cos(2)\n\
    zt = 10 - 10 * sin(2)\n\
    ytop = yt + (70 - zt) * tan(2)\n\
    side = extrude(polyline([[-yt, zt], arc([0, 0], [yt, zt]), [ytop, 70], [-ytop, 70], [-yt, zt]], plane=YZ), 60, symmetric=true)\n\
    arms = extrude(outer, 40, symmetric=true) & side\n\
    hub = arms + cylinder(13, 27).move(0, 0, 40)\n\
    cut = hub - extrude(rect(22, 41, center=true, plane=XZ).move(0, 0, 19.5) + circle(11, at=[0, 40], plane=XZ), 40, symmetric=true)\n\
    sel = cut.edges() - cut.edges(\">Z\")\n";

const SPLIT: &str = "cannot change from concave to convex";

/// On the T086 reproducer, where both steps of the hint work
/// (`two_stages_with_the_keys_match_the_oracle`). On `YOKE` the second step fails, so the
/// hint does not propose the two steps there (T175).
#[test]
fn mixed_loop_hint_uses_the_keys() {
    let e = err(&format!(
        "{T086}sel = cut.edges(created_by=hub) - cut.edges(\">Z\")\nresult = sel.fillet(2)\n"
    ));
    assert!(e.message.contains(SPLIT), "the split error: {e}");
    assert!(e.hint.contains("concave=true"), "{e}");
    assert!(e.hint.contains("convex=true"), "{e}");
    assert!(
        !e.hint.contains("created_by=cut"),
        "no example that assumes the cut made every convex edge: {e}"
    );
}

#[test]
fn following_the_hint_first_statement_works() {
    let m = metrics(&format!(
        "{YOKE}a = (sel & cut.edges(concave=true)).fillet(2)\nresult = a\n"
    ));
    assert!(m.valid, "valid");
    assert_eq!(m.solids, 1);
}

const T086: &str = "u = extrude(rect(48, 40, center=true, plane=XZ).move(0, 0, 20) + circle(24, at=[0, 40], plane=XZ), 22, symmetric=true)\n\
    hub = u + cylinder(13, 27).move(0, 0, 40)\n\
    cut = hub - extrude(rect(22, 41, center=true, plane=XZ).move(0, 0, 19.5) + circle(11, at=[0, 40], plane=XZ), 40, symmetric=true)\n";

#[test]
fn two_stages_with_the_keys_match_the_oracle() {
    let m = metrics(&format!(
        "{T086}sel = cut.edges(created_by=hub) - cut.edges(\">Z\")\n\
         a = (sel & cut.edges(concave=true)).fillet(2)\n\
         result = (a.edges(created_by=hub) - a.edges(\">Z\") - a.edges(created_by=a) & a.edges(convex=true)).fillet(2)\n"
    ));
    assert!(m.valid, "valid");
    assert_eq!(m.solids, 1);
    let want = 40991.25609273811;
    assert!(
        (m.volume - want).abs() <= 1e-6 * want,
        "volume {}, expected {want}",
        m.volume
    );
}
