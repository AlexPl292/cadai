//! T074 acceptance checks: a fillet or shell that fails at a tangent contact says so.
//!
//! Provenance:
//! - Figure-eight body 30 high (circles r20 at x = ±30, concave R40 arcs between them). A
//!   tube r13 along Y with its axis at z = 17 touches the top face z = 30 along its top line
//!   (13 + 17 = 30), so the curves where it meets the R40 walls end at a zero angle on
//!   z = 30. OCCT (build123d too) fails the R3 fillet of these curves at every radius tried
//!   (3, 2, 1.5, 1, 0.5): the contact, not the radius, is the cause.
//! - With the axis at z = 16.999 the fillet works. Volume oracle:
//!   `tests/oracle/tangent_tube_nudged.py` (build123d, `oracle/measure.py`):
//!   102008.07171099137.

use cad_kernel::{Kernel, OcctKernel};
use cad_lang::{eval, LangError};

const BODY: &str = "c = 30\n\
     yc = sqrt(60 * 60 - c * c)\n\
     tx = c * 40 / 60\n\
     ty = yc * 20 / 60\n\
     outline = polyline([[tx, ty], arc([c + 20, 0], [tx, -ty]), arc([0, -(yc - 40)], [-tx, -ty]), arc([-c - 20, 0], [-tx, ty]), arc([0, yc - 40], [tx, ty])])\n";

fn tube(z: &str) -> String {
    format!("tube = cylinder(13, 40).rotate(-90, X).move(0, -20, {z})\njoined = body + tube\n")
}

const FILLET: &str =
    "f = (joined.edges(created_by=tube) & joined.edges(created_by=body)).fillet(3)\n";

fn err(src: &str) -> LangError {
    match eval(&OcctKernel, src) {
        Ok(_) => panic!("expected an error for {src:?}"),
        Err(e) => {
            assert!(!e.hint.trim().is_empty(), "error without a hint: {e}");
            e
        }
    }
}

/// The points written as "tangent contact at (x, y, z)" in `text`.
fn contacts(text: &str) -> Vec<[f64; 3]> {
    let key = "tangent contact at (";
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

fn assert_names_top_contact(e: &LangError) {
    let found = contacts(&e.message);
    assert!(!found.is_empty(), "names the contact: {e}");
    for p in &found {
        assert!(
            (p[2] - 30.0).abs() <= 0.01,
            "contact on the top face: {p:?} in {e}"
        );
    }
}

fn assert_fillet_hint(e: &LangError) {
    let hint = e.hint.to_lowercase();
    assert!(!hint.contains("smaller"), "no radius advice: {e}");
    assert!(hint.contains("radius"), "says no radius helps: {e}");
    assert!(
        hint.contains("0.001"),
        "names the move off the tangency: {e}"
    );
}

#[test]
fn fillet_into_a_tangent_contact_names_it() {
    let src = format!("{BODY}body = extrude(outline, 30)\n{}{FILLET}", tube("17"));
    let e = err(&src);
    assert_eq!((e.line, e.col), (9, 69), "{e}");
    assert_names_top_contact(&e);
    assert_fillet_hint(&e);
}

#[test]
fn fillet_next_to_a_contact_through_a_rounded_rim_names_it() {
    let src = format!(
        "{BODY}body = extrude(outline, 30).edges(\">Z\").fillet(6)\n{}{FILLET}",
        tube("17")
    );
    let e = err(&src);
    assert_eq!((e.line, e.col), (9, 69), "{e}");
    assert_names_top_contact(&e);
    assert_fillet_hint(&e);
}

#[test]
fn the_tube_moved_off_the_tangency_fillets_like_the_oracle() {
    let src = format!(
        "{BODY}body = extrude(outline, 30)\n{}{FILLET}",
        tube("16.999")
    );
    let m = eval(&OcctKernel, &src).unwrap_or_else(|e| panic!("{e}"));
    let v = OcctKernel.volume(m.result()).unwrap();
    let oracle = 102008.07171099137;
    assert!((v - oracle).abs() <= 1e-6 * oracle, "{v} vs {oracle}");
    assert!(OcctKernel.is_valid(m.result()).unwrap());
}

#[test]
fn shell_at_a_tangent_contact_names_it() {
    let src = format!(
        "{BODY}body = extrude(outline, 30)\n{}r = joined.shell(joined.faces(\"<Z\"), 3)\n",
        tube("17")
    );
    let e = err(&src);
    assert_eq!((e.line, e.col), (9, 12), "{e}");
    assert_names_top_contact(&e);
    let hint = e.hint.to_lowercase();
    assert!(
        hint.contains("0.001"),
        "names the move off the tangency: {e}"
    );
    assert!(hint.contains("offset2d"), "names the cavity cut: {e}");
}

#[test]
fn a_fillet_failure_without_a_contact_does_not_mention_one() {
    for src in [
        // Step 2 high under a radius 3 (T065 fixture).
        "base = box(40, 20, 10)\ns = base + box(10, 20, 2).move(0, 0, 10)\n\
         r = s.edges(\"|Y\", min_x=9).fillet(3)\n",
        // One edge of a 10 mm cube with radius 11: wider than both faces.
        "b = box(10, 10, 10)\nr = b.edges(\"|Z\", max_x=1, max_y=1).fillet(11)\n",
    ] {
        let e = err(src);
        let text = format!("{} {}", e.message, e.hint).to_lowercase();
        assert!(!text.contains("tangent"), "no false alarm: {e}");
    }
}

/// Review checks. A square-to-circle loft has sharp edges whose angle fades to zero at the
/// circle (tangent contacts), but they are not why a too-large fillet or shell fails:
/// `l.edges(">Z").fillet(1)` and `fillet(2)` work on this loft (measured on the base
/// commit 9d415b1, `cad eval`).
const LOFT: &str = "l = loft([rect(20, 20, center=true), circle(8, plane=XY.offset(25))])\n";

#[test]
fn a_too_large_fillet_next_to_a_contact_is_not_blamed_on_it() {
    let e = err(&format!("{LOFT}r = l.edges(\">Z\").fillet(20)\n"));
    assert!(
        !e.hint.to_lowercase().contains("no radius helps"),
        "a smaller radius works here: {e}"
    );
}

#[test]
fn a_shell_error_at_a_contact_keeps_the_kernel_message() {
    let e = err(&format!("{LOFT}r = l.shell(l.faces(\"<Z\"), 15)\n"));
    assert!(
        e.message.contains("likely too large"),
        "keeps the kernel text: {e}"
    );
}

#[test]
fn no_other_edges_line_when_every_edge_fails() {
    // Four ribs 2 × 20 × 2: each of the 8 selected upper edges fails alone with radius 3.
    let e = err("base = box(60, 20, 10)\n\
                 rib = box(2, 20, 2).move(5, 0, 10)\n\
                 s = base + rib.pattern_linear(X, 4, 10)\n\
                 r = s.edges(\"|Y\", min_z=11).fillet(3)\n");
    assert!(!e.message.contains("The other edges"), "{e}");
}
