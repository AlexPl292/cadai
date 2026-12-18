//! T085 acceptance checks: a fillet of two edges that bound one face closer than twice the
//! radius names the pair and their distance, and the hint gives a radius that fits.
//!
//! Provenance (analytic):
//! - Ring r12 − r7 (concentric): the top annulus is 12 − 7 = 5 wide.
//! - Rib 40 × 5 × 10: the top face is 5 wide between the two long top edges.
//! - Pocket from z = 10, 5 deep, of the disk r20 at (30, 30) minus the disk r16 at
//!   (31, 30): the floor at z = 5 is an eccentric annulus, narrowest at +X:
//!   20 − (16 + 1) = 3.

use cad_kernel::{Kernel, OcctKernel};
use cad_lang::{eval, LangError};

const RING: &str = "ring = cylinder(12, 10) - cylinder(7, 10)\n";
const RIB: &str = "rib = box(40, 5, 10)\n";
const POCKET: &str = "plate = box(60, 60, 10)\n\
    p = plate.pocket(circle(20, at=[30, 30], plane=XY.offset(10)) - circle(16, at=[31, 30], plane=XY.offset(10)), 5)\n";

fn err(src: &str) -> LangError {
    match eval(&OcctKernel, src) {
        Ok(_) => panic!("expected an error for {src:?}"),
        Err(e) => {
            assert!(!e.hint.trim().is_empty(), "error without a hint: {e}");
            e
        }
    }
}

fn valid(src: &str) {
    let m = eval(&OcctKernel, src).unwrap_or_else(|e| panic!("{e}"));
    assert!(OcctKernel.is_valid(m.result()).unwrap(), "{src}");
}

/// The error names the pair `a`, `b` in the sentence that says they are `gap` apart, says
/// that two rounds need 2 × radius, and the hint gives a radius below `gap / 2`.
fn assert_pair(e: &LangError, a: &str, b: &str, gap: &str, half: &str) {
    let key = format!("are {gap} apart");
    let at = e
        .message
        .find(&key)
        .unwrap_or_else(|| panic!("says `{key}`: {e}"));
    let sentence_start = e.message[..at].rfind(". ").map_or(0, |i| i + 2);
    let sentence = &e.message[sentence_start..at];
    assert!(sentence.contains(a), "names `{a}` in the pair: {e}");
    assert!(sentence.contains(b), "names `{b}` in the pair: {e}");
    if a == b {
        assert!(
            sentence.matches(a).count() >= 2,
            "names both `{a}` edges: {e}"
        );
    }
    assert!(
        e.message.contains("2 × radius"),
        "says rounds need 2 × radius: {e}"
    );
    assert!(
        e.hint.contains(&format!("below {half}")),
        "hint gives the radius: {e}"
    );
    assert!(!e.hint.contains("in groups"), "no group hint: {e}");
}

#[test]
fn concentric_ring_names_the_pair() {
    let e = err(&format!("{RING}f = ring.edges(\">Z\").fillet(3)\n"));
    // `fillet` starts at column 22 of line 2 (counted with awk).
    assert_eq!((e.line, e.col), (2, 22), "{e}");
    assert_pair(&e, "circle (radius 12)", "circle (radius 7)", "5", "2.5");
}

#[test]
fn rib_names_the_pair() {
    let e = err(&format!("{RIB}f = rib.edges(\">Z\", \"|X\").fillet(3)\n"));
    // `fillet` starts at column 27 of line 2 (counted with awk).
    assert_eq!((e.line, e.col), (2, 27), "{e}");
    assert_pair(&e, "line (length 40)", "line (length 40)", "5", "2.5");
}

#[test]
fn eccentric_pocket_floor_names_the_narrowest_gap() {
    let e = err(&format!(
        "{POCKET}a = p.edges(created_by=p, min_z=4.9, max_z=5.1).fillet(2)\n"
    ));
    // `fillet` starts at column 49 of line 3 (counted with awk).
    assert_eq!((e.line, e.col), (3, 49), "{e}");
    assert_pair(&e, "circle (radius 20)", "circle (radius 16)", "3", "1.5");
}

#[test]
fn concentric_ring_at_exactly_twice_the_radius_names_the_pair() {
    // Review check: the annulus is 5 wide, radius 2.5: the rounds meet over the whole face.
    let e = err(&format!("{RING}f = ring.edges(\">Z\").fillet(2.5)\n"));
    assert_eq!((e.line, e.col), (2, 22), "{e}");
    assert_pair(&e, "circle (radius 12)", "circle (radius 7)", "5", "2.5");
}

#[test]
fn following_the_hint_works() {
    valid(&format!("{RING}f = ring.edges(\">Z\").fillet(2.4)\n"));
    valid(&format!(
        "{POCKET}a = p.edges(created_by=p, min_z=4.9, max_z=5.1).fillet(1.4)\n"
    ));
}
