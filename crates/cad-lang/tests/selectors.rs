//! T007 acceptance checks (language part): semantic selectors `faces(...)`, `edges(...)`,
//! `face(...)`, `edge(...)`.
//!
//! Provenance of expected values: analytic, from the placement rules in `grammar/cad.ebnf`.
//! Box 10 × 20 × 30 at the origin: top face centre (5, 10, 30), area 200; 4 edges at z = 30;
//! 4 vertical edges of length 30. A cylinder hole has 1 cylindrical face and 3 edges
//! (2 circles of the hole radius + 1 seam line), see `crates/cad-kernel/tests/topology.rs`.

use std::f64::consts::PI;

use cad_core::select::{Entity, Selection};
use cad_kernel::{GeomKind, OcctKernel, OcctShape};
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

fn count(src: &str) -> usize {
    sel(src).items.len()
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

fn kinds(s: &Selection, kind: GeomKind) -> usize {
    s.items.iter().filter(|i| i.kind == kind).count()
}

const BOX: &str = "b = box(10, 20, 30)\n";

/// Plate with two through holes r = 3 at (10, 10) and r = 2 at (30, 10).
const PLATE: &str = "plate = box(40, 20, 5)
h1 = cylinder(3, 5).move(10, 10, 0)
h2 = cylinder(2, 5).move(30, 10, 0)
p = plate - h1 - h2
";

#[test]
fn direction_extremes_and_words() {
    for (s, axis, value) in [
        (">Z", 2, 30.0),
        ("top", 2, 30.0),
        ("<Z", 2, 0.0),
        ("bottom", 2, 0.0),
        (">X", 0, 10.0),
        ("right", 0, 10.0),
        ("<X", 0, 0.0),
        ("left", 0, 0.0),
        (">Y", 1, 20.0),
        ("back", 1, 20.0),
        ("<Y", 1, 0.0),
        ("front", 1, 0.0),
    ] {
        let src = format!("{BOX}sel = b.faces(\"{s}\")");
        let got = sel(&src);
        assert_eq!(got.entity, Entity::Face);
        assert_eq!(got.items.len(), 1, "{s}");
        assert!(
            close(got.items[0].center[axis], value),
            "{s}: {:?}",
            got.items[0]
        );
    }
    let top = sel(&format!("{BOX}sel = faces(b, \">Z\")"));
    assert!(close(top.items[0].size, 200.0));
    // Ties: 4 edges have their centre at z = 30.
    let e = sel(&format!("{BOX}sel = b.edges('>Z')"));
    assert_eq!(e.entity, Entity::Edge);
    assert_eq!(e.items.len(), 4);
    assert!(e.items.iter().all(|i| close(i.center[2], 30.0)));
}

#[test]
fn normal_parallel_perpendicular() {
    assert_eq!(count(&format!("{BOX}sel = b.faces(\"+Z\")")), 1);
    let down = sel(&format!("{BOX}sel = b.faces(\"-Z\")"));
    assert!(close(down.items[0].center[2], 0.0));
    assert_eq!(count(&format!("{BOX}sel = b.faces(\"|Z\")")), 2);
    assert_eq!(count(&format!("{BOX}sel = b.faces(\"#Z\")")), 4);
    assert_eq!(count(&format!("{BOX}sel = b.edges(\"|Z\")")), 4);
    assert_eq!(count(&format!("{BOX}sel = b.edges(\"#Z\")")), 8);
}

#[test]
fn geometry_type_filters() {
    assert_eq!(count(&format!("{PLATE}sel = p.faces(\"%CYLINDER\")")), 2);
    assert_eq!(
        count(&format!("{PLATE}sel = p.faces(type=\"cylinder\")")),
        2
    );
    assert_eq!(count(&format!("{PLATE}sel = p.faces(type=\"plane\")")), 6);
    assert_eq!(count(&format!("{PLATE}sel = p.edges(type=\"circle\")")), 4);
    assert_eq!(count(&format!("{PLATE}sel = p.edges(\"%LINE\")")), 14);
}

#[test]
fn filters_combine() {
    // Circles at the top face: one per hole, at z = 5.
    let s = sel(&format!("{PLATE}sel = p.edges(\"%CIRCLE\", \">Z\")"));
    assert_eq!(s.items.len(), 2);
    assert!(s.items.iter().all(|i| close(i.center[2], 5.0)));
    // Extreme filters run after the others, whatever the order.
    assert_eq!(
        count(&format!("{PLATE}sel = p.edges(\">Z\", type=\"circle\")")),
        2
    );
    // Size: radius.
    let r2 = sel(&format!("{PLATE}sel = p.edges(type=\"circle\", radius=2)"));
    assert_eq!(r2.items.len(), 2);
    assert!(r2.items.iter().all(|i| close(i.radius.unwrap(), 2.0)));
    assert_eq!(count(&format!("{PLATE}sel = p.faces(min_radius=2.5)")), 1);
    assert_eq!(count(&format!("{PLATE}sel = p.faces(max_radius=2.5)")), 1);
    // Size: length and area.
    assert_eq!(count(&format!("{BOX}sel = b.edges(min_length=25)")), 4);
    assert_eq!(count(&format!("{BOX}sel = b.edges(max_length=15)")), 4);
    assert_eq!(count(&format!("{BOX}sel = b.faces(min_area=500)")), 2);
    assert_eq!(count(&format!("{BOX}sel = b.faces(max_area=250)")), 2);
    // Position of the centre: the r = 3 hole at x = 10 has its 2 circles left of x = 20.
    let left = sel(&format!("{PLATE}sel = p.edges(\"%CIRCLE\", max_x=20)"));
    assert_eq!(left.items.len(), 2);
    assert!(left.items.iter().all(|i| close(i.radius.unwrap(), 3.0)));
    assert_eq!(count(&format!("{BOX}sel = b.faces(min_z=1, max_z=29)")), 4);
    assert_eq!(
        count(&format!("{BOX}sel = b.faces(\"#Z\", min_x=1, max_x=9)")),
        2
    );
}

#[test]
fn single_selectors() {
    let f = sel(&format!("{BOX}sel = b.face(\">Z\")"));
    assert_eq!(f.items.len(), 1);
    let e = sel(&format!("{BOX}sel = b.edge(\">Z\", \">X\")"));
    assert_eq!(e.items.len(), 1);
    assert!(close(e.items[0].center[0], 10.0) && close(e.items[0].center[2], 30.0));
}

/// Plate with a bore of radius `r` (cut first), then moved; the bore's edges keep their
/// meaning whatever `r` is.
fn bore_model(r: f64) -> String {
    format!(
        "r = {r}
plate = box(40, 20, 5)
bore = cylinder(r, 5).move(20, 10, 0)
part = (plate - bore).move(0, 0, 10)
sel = part.edges(created_by=bore)
walls = part.faces(created_by=bore)
plate_faces = part.faces(created_by=plate)
"
    )
}

#[test]
fn created_by_is_stable_when_an_earlier_dimension_changes() {
    for r in [3.0, 5.0, 1.5] {
        let m = ok(&bore_model(r));
        let s = m.selection("sel").expect("sel");
        assert_eq!(s.items.len(), 3, "r = {r}: {:?}", s.items);
        assert_eq!(kinds(s, GeomKind::Circle), 2, "r = {r}");
        assert_eq!(kinds(s, GeomKind::Line), 1, "r = {r}");
        for c in s.items.iter().filter(|i| i.kind == GeomKind::Circle) {
            assert!(close(c.radius.unwrap(), r), "r = {r}: {c:?}");
            assert!(close(c.size, 2.0 * PI * r), "r = {r}: {c:?}");
        }
        let walls = m.selection("walls").expect("walls");
        assert_eq!(walls.items.len(), 1);
        assert_eq!(walls.items[0].kind, GeomKind::Cylinder);
        assert!(close(walls.items[0].radius.unwrap(), r));
        assert_eq!(
            m.selection("plate_faces").expect("plate_faces").items.len(),
            6
        );
    }
}

#[test]
fn created_by_accepts_a_string() {
    let src = format!("{}sel2 = part.edges(created_by=\"bore\")", bore_model(3.0));
    assert_eq!(ok(&src).selection("sel2").unwrap().items.len(), 3);
}

#[test]
fn created_by_unknown_tag_lists_tags() {
    let src = format!("{}x = part.edges(created_by=bor)", bore_model(3.0));
    let e = err(&src);
    assert_eq!(e.line, 8, "{e}");
    let text = e.to_string();
    assert!(text.contains("bore") && text.contains("plate"), "{text}");
    assert!(
        text.contains("Did you mean `bore`") || text.contains("bore"),
        "{text}"
    );
}

#[test]
fn empty_selection_is_an_error_listing_what_matched() {
    let e = err(&format!("{BOX}x = b.edges(type=\"circle\")"));
    assert_eq!((e.line, e.col), (2, 7), "{e}");
    let text = e.to_string();
    assert!(text.contains("12 edges"), "names the candidates: {text}");
    assert!(text.contains("line"), "lists the types present: {text}");

    let e = err(&format!("{BOX}x = b.faces(\">Z\", min_area=1000)"));
    let text = e.to_string();
    assert!(
        text.contains("min_area"),
        "names the filter that emptied it: {text}"
    );
}

#[test]
fn ambiguous_single_selection_lists_matches() {
    let e = err(&format!("{BOX}x = b.edge(\">Z\")"));
    let text = e.to_string();
    assert!(text.contains("4 edges"), "{text}");
    assert!(text.contains("line"), "lists the matches: {text}");
    assert!(text.contains("30"), "lists their centres: {text}");
}

#[test]
fn bad_selector_strings() {
    let e = err(&format!("{BOX}x = b.faces(\"^Z\")"));
    assert_eq!((e.line, e.col), (2, 13), "{e}");
    assert!(e.to_string().contains("^Z"), "{e}");
    assert!(e.hint.contains(">Z"), "hint shows the syntax: {e}");

    let e = err(&format!("{BOX}x = b.faces(type=\"circel\")"));
    assert!(e.to_string().contains("circle"), "suggests the type: {e}");

    let e = err(&format!("{BOX}x = b.edges(\"+Z\")"));
    assert!(e.to_string().contains("|Z"), "points to the edge form: {e}");

    let e = err(&format!("{BOX}x = b.faces(radius=\"big\")"));
    assert!(e.to_string().contains("radius"), "{e}");

    let e = err(&format!("{BOX}x = b.faces(colour=\"red\")"));
    assert!(e.to_string().contains("colour"), "{e}");

    let e = err("x = faces(3, \">Z\")");
    assert!(e.to_string().contains("shape"), "{e}");
}

#[test]
fn strings_only_where_selectors_take_them() {
    let e = err("x = box(\"10\", 1, 1)");
    assert!(e.to_string().contains("string"), "{e}");
    let e = err("x = \"abc");
    assert!(e.to_string().contains("string"), "unterminated string: {e}");
    assert_eq!((e.line, e.col), (1, 5), "{e}");
}

#[test]
fn selections_are_not_parts() {
    let m = ok(&format!("{BOX}sel = b.faces(\">Z\")"));
    assert_eq!(m.result_name, "b");
    assert_eq!(m.parts.len(), 1);
    let e = err(&format!("{BOX}s = b.faces(\">Z\")\nx = s + b"));
    assert!(e.to_string().contains("selection"), "{e}");
}

#[test]
fn type_selector_without_a_name_is_not_a_selector() {
    // Review check: `"%"` names no geometry type.
    let e = err(&format!("{BOX}x = b.faces(\"%\")"));
    assert!(!e.to_string().contains("type ``"), "empty type name: {e}");
    assert!(e.to_string().contains("not a selector"), "{e}");
}
