//! T282 acceptance checks: a fillet selection that holds some, but not all, of the concave
//! edges between a plate's plane face and a ring wall. The ring round rounds every edge between
//! those two faces, so the error names the unselected ones (a pasteable selector), says that
//! selecting them too works, and offers no order recipe that cadai tried and saw fail.
//!
//! The part is T281's (`step_ring_rounds.rs`): a plate `frame` (hull of a hub and a ring
//! segment) whose top meets the ring's R88 inner wall in two step edges, one at +y and one at
//! −y (both on the plane z = 8, one R88 wall face, one plate top face). The selections hold
//! only the +y one.
//!
//! Provenance: the missing edge is fixed by the part's construction (no measured value): the
//! R88 circle arc at z = 8 with its centre of mass at y < 0. The way out is checked by running
//! it: the selection plus the error's selector gives one valid solid.

use cad_kernel::{GeomKind, Kernel, OcctKernel};
use cad_lang::{eval, LangError};

const HEAD: &str = "t1 = -30\n\
     t2 = 30\n\
     x0 = 30\n\
     ring_p = polyline([[88 * cos(t1), 88 * sin(t1)], radius_arc([88 * cos(t2), 88 * sin(t2)], 88), radius_arc([112 * cos(t2), 112 * sin(t2)], -12), radius_arc([112 * cos(t1), 112 * sin(t1)], -112), radius_arc([88 * cos(t1), 88 * sin(t1)], -12)])\n\
     hub = cylinder(17.5, 24).move(0, 0, -8)\n\
     frame = extrude(hull([circle(17.5), ring_p]), 8)\n\
     ring = extrude(ring_p, 16).move(0, 0, -4)\n\
     cut_p = fillet2d(circle(88) & rect(88 - x0, 40, at=[(88 + x0) / 2, 0]), 2, at=[[sqrt(88 ^ 2 - 400), -20], [sqrt(88 ^ 2 - 400), 20]])\n\
     cutout = extrude(cut_p, 20).move(0, 0, -5)\n\
     body = hub + frame + ring - cutout\n\
     rim = body.edges(created_by=cutout, min_z=7.9, max_z=8.1) - body.edges(radius=88)\n\
     step = body.edges(created_by=ring, concave=true, min_z=7.9, max_z=8.1)\n";

/// The issue's reproducer: the rim and the step at +y only, on `body`.
const H: (&str, &str) = ("rim + (step & body.edges(min_y=0))", "body");
/// The same after the rim was rounded: the +y step edges of `a` only.
const HB: (&str, &str) = (
    "a.edges(created_by=ring, concave=true, min_z=7.9, max_z=8.1, min_y=0)",
    "a",
);

fn src(sel: &str) -> String {
    format!("{HEAD}a = rim.fillet(2)\nresult = ({sel}).fillet(2)\n")
}

fn err(sel: &str) -> LangError {
    match eval(&OcctKernel, &src(sel)) {
        Ok(_) => panic!("expected an error for {sel:?}"),
        Err(e) => e,
    }
}

/// The selector that the error adds to the selection: the code span `(<edges>) + <sel>`.
fn added_selector(e: &LangError) -> String {
    let text = format!("{e}");
    let start = "`(<edges>) + ";
    let at = text
        .find(start)
        .unwrap_or_else(|| panic!("no `(<edges>) + <selector>` way out: {e}"))
        + start.len();
    let len = text[at..]
        .find('`')
        .unwrap_or_else(|| panic!("the way out's code span does not end: {e}"));
    text[at..at + len].to_string()
}

fn check(case: (&str, &str)) {
    let (sel, var) = case;
    let e = err(sel);
    let text = format!("{e}");
    assert!(
        !text.contains("cadai tried this order itself"),
        "offers a recipe that cadai saw fail: {e}"
    );
    assert!(text.contains("works"), "says that the way out works: {e}");
    let added = added_selector(&e);
    assert!(
        added.starts_with(&format!("{var}.edges(")),
        "the selector selects on `{var}`: {added}"
    );
    // The selector holds exactly the missing edge: the R88 step edge at −y.
    let probe = format!("{HEAD}a = rim.fillet(2)\nmissing = {added}\nresult = body\n");
    let m = eval(&OcctKernel, &probe).unwrap_or_else(|e| panic!("selector {added}: {e}"));
    let missing = &m.selections.iter().find(|(n, _)| n == "missing").unwrap().1;
    assert_eq!(missing.items.len(), 1, "one edge in {added}: {missing:?}");
    let edge = &missing.items[0];
    assert_eq!(edge.kind, GeomKind::Circle, "{edge:?}");
    assert!((edge.radius.unwrap() - 88.0).abs() < 1e-6, "{edge:?}");
    assert!(
        edge.center[1] < 0.0 && (edge.center[2] - 8.0).abs() < 1e-6,
        "{edge:?}"
    );
    // The way out works: one valid solid.
    let m = eval(&OcctKernel, &src(&format!("({sel}) + {added}")))
        .unwrap_or_else(|e| panic!("the way out `({sel}) + {added}` fails: {e}"));
    let k = OcctKernel;
    assert!(k.is_valid(m.result()).unwrap(), "valid");
    assert_eq!(k.solids(m.result()).unwrap().len(), 1, "one solid");
}

#[test]
fn a_partial_ring_selection_names_the_missing_edges() {
    check(H);
}

#[test]
fn a_partial_ring_selection_after_an_earlier_round_names_the_missing_edges() {
    check(HB);
}
