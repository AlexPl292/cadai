//! T156 acceptance checks: a fillet or chamfer that runs on along tangent edges tags the
//! faces it makes on those edges too.
//!
//! Provenance of expected values: analytic.
//! - `rect(40, 20).fillet2d(5).extrude(10)`: 10 faces (top, bottom, 4 planar sides, 4 quarter
//!   cylinders). The top outline is 4 lines and 4 quarter arcs, each tangent to its
//!   neighbours (a closed G1 loop of 8 edges). A fillet or chamfer of one edge of the loop
//!   runs on along the whole loop and makes one face per loop edge: 8 faces. For the fillet
//!   these are 4 cylinders (on the lines) and 4 tori (on the arcs).
//! - `box(40, 20, 10)`: its 4 `|Z` edges meet no tangent edge; a fillet of them makes 4
//!   cylinder faces.

use cad_core::select::Selection;
use cad_kernel::{GeomKind, OcctKernel, OcctShape};
use cad_lang::{eval, Model, Session};

const ROUNDED: &str = "p = rect(40, 20).fillet2d(5).extrude(10)\n";
const BOX: &str = "p = box(40, 20, 10)\n";

fn ok(src: &str) -> Model<OcctShape> {
    match eval(&OcctKernel, src) {
        Ok(m) => m,
        Err(e) => panic!("expected success for {src:?}, got: {e}"),
    }
}

fn tagged(src: &str) -> Selection {
    let src = format!("{src}sel = r.faces(created_by=r)\nresult = r\n");
    ok(&src)
        .selection("sel")
        .unwrap_or_else(|| panic!("no selection `sel` in {src:?}"))
        .clone()
}

fn features(src: &str) -> String {
    let k = OcctKernel;
    let mut s = Session::new(&k);
    let obs = s.eval(src).expect("program evaluates");
    obs.lines()
        .find(|l| l.contains("features:"))
        .unwrap_or_else(|| panic!("no `features:` line in:\n{obs}"))
        .to_string()
}

fn kinds(s: &Selection, kind: GeomKind) -> usize {
    s.items.iter().filter(|i| i.kind == kind).count()
}

#[test]
fn fillet_of_one_loop_edge_tags_all_eight_rounds() {
    let src = format!("{ROUNDED}r = p.fillet(p.edge(\">Z\", \">Y\"), 1)\n");
    let sel = tagged(&src);
    assert_eq!(sel.items.len(), 8, "tagged faces: {sel:?}");
    assert_eq!(kinds(&sel, GeomKind::Cylinder), 4, "tagged faces: {sel:?}");
    assert_eq!(kinds(&sel, GeomKind::Torus), 4, "tagged faces: {sel:?}");
    let line = features(&src);
    assert!(line.contains("r 8"), "feature summary: {line}");
}

#[test]
fn chamfer_of_one_loop_edge_tags_all_eight_faces() {
    let src = format!("{ROUNDED}r = p.chamfer(p.edge(\">Z\", \">Y\"), 1)\n");
    let sel = tagged(&src);
    assert_eq!(sel.items.len(), 8, "tagged faces: {sel:?}");
    let line = features(&src);
    assert!(line.contains("r 8"), "feature summary: {line}");
}

#[test]
fn fillet_without_propagation_keeps_its_count() {
    let src = format!("{BOX}r = p.fillet(p.edges(\"|Z\"), 1)\n");
    let sel = tagged(&src);
    assert_eq!(sel.items.len(), 4, "tagged faces: {sel:?}");
    assert_eq!(kinds(&sel, GeomKind::Cylinder), 4, "tagged faces: {sel:?}");
    let line = features(&src);
    assert!(line.contains("r 4"), "feature summary: {line}");
}
