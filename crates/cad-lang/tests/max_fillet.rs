//! T145 acceptance checks: `max_fillet(edges, tol=...)` returns the largest radius that works
//! for a selection, and a failed fillet names the largest radius that works there.
//!
//! Provenance (analytic):
//! - A round of one edge must touch both faces of the edge `r` away from it, so it fits only
//!   while `r` < the width of the narrower face across the edge. Box 10 × 20 × 30, edge
//!   along Z at the origin: faces 10 and 20 wide → largest radius w = 10.
//! - Slot end: the two edges along Z at the x = 40 end of a bar 40 × 10 × 5. Their rounds
//!   share the end face, 10 wide, and fit only while 2r < 10 → largest radius w/2 = 5
//!   (the full round of the end).
//! - The four edges along Z of the box 10 × 20 × 30: the rounds of the edges at the ends of
//!   the 10 wide faces meet there → largest radius 5.
//! - Volume of the slot end rounded with r: 40·10·5 − 2·(r² − πr²/4)·5.
//! - The radius found by bisection works, so it is at most the true limit: w − tol ≤ m < w.
//!   OCCT rounds the edges at 9.9999 (box) and 4.9999 (slot) and fails at 10 and 5
//!   (checked with `cad eval`), so the limit is the formula's value.
//! - Tangent contact (T074 figure-eight body with the tube touching its top face): OCCT
//!   fails the fillet of the contact curves at every radius down to 0.003 (checked with
//!   `cad eval` at 3, 0.1, 0.01, 0.003), so no radius can be named.

use cad_kernel::{Kernel, OcctKernel};
use cad_lang::{eval, LangError};

const BOX_EDGE: &str = "b = box(10, 20, 30)\ne = b.edges(\"|Z\", max_x=0.1, max_y=0.1)\n";
const SLOT_END: &str = "b = box(40, 10, 5)\ne = b.edges(\"|Z\", min_x=39.9)\n";

const CONTACT: &str = "c = 30\n\
     yc = sqrt(60 * 60 - c * c)\n\
     tx = c * 40 / 60\n\
     ty = yc * 20 / 60\n\
     outline = polyline([[tx, ty], arc([c + 20, 0], [tx, -ty]), arc([0, -(yc - 40)], [-tx, -ty]), arc([-c - 20, 0], [-tx, ty]), arc([0, yc - 40], [tx, ty])])\n\
     body = extrude(outline, 30)\n\
     tube = cylinder(13, 40).rotate(-90, X).move(0, -20, 17)\n\
     joined = body + tube\n\
     e = joined.edges(created_by=tube) & joined.edges(created_by=body)\n";

fn err(src: &str) -> LangError {
    match eval(&OcctKernel, src) {
        Ok(_) => panic!("expected an error for {src:?}"),
        Err(e) => {
            assert!(!e.hint.trim().is_empty(), "error without a hint: {e}");
            e
        }
    }
}

/// The number that the program `src` binds to `m`, read back as the volume of `box(m, 1, 1)`.
fn value_of_m(src: &str) -> f64 {
    let src = format!("{src}result = box(m, 1, 1)\n");
    match eval(&OcctKernel, &src) {
        Ok(model) => OcctKernel.volume(model.result()).expect("volume"),
        Err(e) => panic!("expected success for {src:?}, got: {e}"),
    }
}

fn assert_within(m: f64, limit: f64, tol: f64) {
    assert!(
        m < limit && m >= limit - tol - 1e-9,
        "{m} must lie in [{} , {limit})",
        limit - tol
    );
}

/// The number written right after "largest radius that works here: R≈" in `text`.
fn named_radius(text: &str) -> Option<f64> {
    let key = "largest radius that works here: R≈";
    let at = text.find(key)? + key.len();
    let digits: String = text[at..]
        .chars()
        .take_while(|c| c.is_ascii_digit() || *c == '.')
        .collect();
    digits.trim_end_matches('.').parse().ok()
}

#[test]
fn box_edge_max_is_the_narrower_face_width() {
    let m = value_of_m(&format!("{BOX_EDGE}m = max_fillet(e, tol=0.01)\n"));
    assert_within(m, 10.0, 0.01);
}

#[test]
fn a_finer_tolerance_gives_a_closer_radius() {
    let m = value_of_m(&format!("{BOX_EDGE}m = max_fillet(e, tol=0.0001)\n"));
    assert_within(m, 10.0, 0.0001);
}

#[test]
fn slot_end_max_is_half_the_width() {
    let m = value_of_m(&format!("{SLOT_END}m = max_fillet(e, tol=0.01)\n"));
    assert_within(m, 5.0, 0.01);
}

#[test]
fn method_and_default_tolerance_forms() {
    // Default tolerance 0.01.
    let m = value_of_m(&format!("{SLOT_END}m = e.max_fillet()\n"));
    assert_within(m, 5.0, 0.01);
    let m = value_of_m(&format!("{SLOT_END}m = b.max_fillet(e, tol=0.05)\n"));
    assert_within(m, 5.0, 0.05);
}

#[test]
fn several_edges_that_meet_on_a_face_share_it() {
    let m = value_of_m("b = box(10, 20, 30)\nm = b.edges(\"|Z\").max_fillet(tol=0.01)\n");
    assert_within(m, 5.0, 0.01);
}

#[test]
fn the_found_radius_rounds_the_edges() {
    let src = format!("{SLOT_END}m = max_fillet(e)\nresult = b.fillet(e, m)\n");
    let model = eval(&OcctKernel, &src).unwrap_or_else(|e| panic!("{e}"));
    let v = OcctKernel.volume(model.result()).unwrap();
    assert!(OcctKernel.is_valid(model.result()).unwrap());
    // r is within 0.01 below 5: the volume of the formula between r = 4.99 and r = 5.
    let vol = |r: f64| 2000.0 - 2.0 * (r * r - std::f64::consts::PI * r * r / 4.0) * 5.0;
    assert!(v <= vol(4.99) + 1e-6 && v >= vol(5.0) - 1e-6, "volume {v}");
}

#[test]
fn a_bad_tolerance_is_an_error() {
    for tol in ["0", "-1"] {
        let e = err(&format!("{BOX_EDGE}m = max_fillet(e, tol={tol})\n"));
        assert_eq!(e.line, 3, "{e}");
        assert!(e.message.contains("tol"), "names the argument: {e}");
    }
}

#[test]
fn edges_without_a_corner_are_an_error() {
    // The seam line of a cylinder joins its side face to itself, smoothly: nothing to round.
    let e = err("c = cylinder(5, 10)\nm = max_fillet(c.edges(\"|Z\"))\n");
    assert_eq!(e.line, 2, "{e}");
}

#[test]
fn no_working_radius_is_an_error_not_a_number() {
    let e = err(&format!("{CONTACT}m = max_fillet(e)\n"));
    assert_eq!(e.line, 10, "{e}");
    assert!(
        e.message.contains("no radius"),
        "says that no radius works: {e}"
    );
}

#[test]
fn a_failed_fillet_names_the_largest_radius_of_one_edge() {
    let e = err(&format!("{BOX_EDGE}r = b.fillet(e, 15)\n"));
    let r = named_radius(&e.message).unwrap_or_else(|| panic!("no radius named: {e}"));
    assert!((9.8..10.0).contains(&r), "R≈{r} for the limit 10: {e}");
}

#[test]
fn a_failed_slot_end_fillet_names_half_the_width() {
    let e = err(&format!("{SLOT_END}r = b.fillet(e, 5)\n"));
    let r = named_radius(&e.message).unwrap_or_else(|| panic!("no radius named: {e}"));
    assert!((4.9..5.0).contains(&r), "R≈{r} for the limit 5: {e}");
}

#[test]
fn a_failed_fillet_of_edges_that_overlap_names_the_shared_limit() {
    let e = err("b = box(10, 20, 30)\nr = b.edges(\"|Z\").fillet(9.9)\n");
    let r = named_radius(&e.message).unwrap_or_else(|| panic!("no radius named: {e}"));
    assert!((4.9..5.0).contains(&r), "R≈{r} for the limit 5: {e}");
}

#[test]
fn a_tolerance_coarser_than_the_part_still_finds_a_radius() {
    // Review: the halving stopped at `tol`, so tol = 40 tried no radius below 30 and said
    // that none works, though R9.99 does. The limit is 10 (formula above).
    let m = value_of_m(&format!("{BOX_EDGE}m = max_fillet(e, tol=40)\n"));
    assert!(m > 0.0 && m < 10.0, "{m} must be a radius that works");
}

#[test]
fn a_tiny_largest_radius_is_not_written_as_zero() {
    // Review: a step 0.00003 high under the edge; the largest radius is below 0.00005, which
    // 4 decimals print as "R≈0".
    let e = err("b = box(10, 10, 10) + box(5, 10, 0.00003).move(0, 0, 10)\n\
         result = b.fillet(b.edges(\"|Y\", min_z=10.00001, min_x=4.9, max_x=5.1), 0.01)\n");
    if let Some(r) = named_radius(&e.message) {
        assert!(r > 0.0, "a named radius must not be 0: {e}");
    }
}

#[test]
fn a_fillet_that_no_radius_rounds_says_none_was_found() {
    let e = err(&format!("{CONTACT}r = joined.fillet(e, 3)\n"));
    assert!(named_radius(&e.message).is_none(), "names no radius: {e}");
    assert!(
        e.message
            .contains("could not find a radius that works here"),
        "says that it could not: {e}"
    );
}
