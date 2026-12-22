//! T065 acceptance checks: fillet and chamfer drop seam and smooth edges, and a failed
//! fillet names the edges that fail.
//!
//! Provenance:
//! - Plate 40 × 40 × 10 with a through hole Ø6: the hole has two circle edges (sharp, 90° to
//!   the plate faces) and one seam line that closes its cylinder face. A seam has no corner,
//!   so filleting the hole edges is the same as filleting only its circles (same model).
//! - Box 20 × 20 × 10 with its vertical edges filleted r = 5: the fillet faces meet the
//!   side planes tangent along vertical lines (smooth edges, no corner).
//! - Step part: box 40 × 20 × 10 plus a block 10 × 20 × 2 on top at x 0..10. The step's
//!   upper edge at x = 10, z = 12 lies between the step top (10 wide) and the step side
//!   (2 high): radius 3 does not fit the 2 mm side. The base edges at x = 40 (z = 0 and
//!   z = 10) lie between faces at least 10 mm wide: radius 3 fits.

use cad_kernel::{Kernel, OcctKernel, OcctShape};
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

fn volume(src: &str) -> f64 {
    OcctKernel.volume(ok(src).result()).unwrap()
}

const HOLE: &str = "p = box(40, 40, 10)\n\
                    h = p.hole(p.face(\">Z\"), at=[20, 20, 10], diameter=6, through=true)\n";

const ROUNDED: &str = "b = box(20, 20, 10)\nc = b.edges(\"|Z\").fillet(5)\n";

const STEP: &str = "base = box(40, 20, 10)\ns = base + box(10, 20, 2).move(0, 0, 10)\n";

#[test]
fn seam_edges_are_dropped_from_a_selection() {
    let all = volume(&format!("{HOLE}r = h.edges(created_by=h).fillet(0.5)\n"));
    let circles = volume(&format!(
        "{HOLE}r = h.edges(\"%CIRCLE\", created_by=h).fillet(0.5)\n"
    ));
    assert!(
        (all - circles).abs() <= 1e-9 * circles,
        "{all} vs {circles}"
    );
}

#[test]
fn a_seam_alone_is_an_error_at_the_selection() {
    let e = err(&format!(
        "{HOLE}r = h.edges(\"%LINE\", created_by=h).fillet(0.5)\n"
    ));
    assert_eq!((e.line, e.col), (3, 7), "{e}");
    let text = e.message.to_lowercase();
    assert!(text.contains("seam"), "{e}");
    assert!(
        !text.contains("too large"),
        "no radius advice for a seam: {e}"
    );
    assert!(e.hint.to_lowercase().contains("sharp"), "{e}");
}

#[test]
fn smooth_edges_alone_are_an_error_at_the_selection() {
    for op in ["fillet(1)", "chamfer(0.5)"] {
        let e = err(&format!(
            "{ROUNDED}r = c.edges(\"|Z\", created_by=c).{op}\n"
        ));
        assert_eq!((e.line, e.col), (3, 7), "{e}");
        let text = e.message.to_lowercase();
        assert!(text.contains("smooth"), "{e}");
        assert!(text.contains("tangent"), "{e}");
        assert!(!text.contains("too large"), "no radius advice: {e}");
        assert!(e.hint.to_lowercase().contains("sharp"), "{e}");
    }
}

#[test]
fn smooth_edges_are_dropped_next_to_sharp_ones() {
    // The top outline of the rounded box: 4 lines and 4 arcs, all sharp (90° to the top).
    // Adding the 8 smooth vertical lines must not change the result.
    let top = volume(&format!("{ROUNDED}r = c.edges(\">Z\").fillet(1)\n"));
    let with_smooth = volume(&format!("{ROUNDED}r = c.edges(min_z=4).fillet(1)\n"));
    assert!(
        (top - with_smooth).abs() <= 1e-9 * top,
        "{top} vs {with_smooth}"
    );
}

#[test]
fn a_failed_fillet_names_the_edge_that_fails_alone() {
    let e = err(&format!("{STEP}r = s.edges(\"|Y\", min_x=9).fillet(3)\n"));
    assert_eq!(e.line, 3, "{e}");
    assert!(
        e.message.contains("(10, 10, 12)"),
        "names the bad edge: {e}"
    );
    assert!(
        !e.message.contains("(40, 10, 0)") && !e.message.contains("(40, 10, 10)"),
        "does not name edges that work alone: {e}"
    );
    assert!(e.message.contains("alone"), "{e}");
}

#[test]
fn every_edge_that_fails_alone_is_listed_with_its_tags() {
    // Review check. Four ribs 2 × 20 × 2 on a base 60 × 20 × 10, at x = 5, 15, 25, 35.
    // Each rib's two upper edges (x and x + 2, z = 12) lie between a 2 mm top and a 2 mm
    // side: radius 3 fits neither alone. 8 edges fail; all must be listed with tag `rib`.
    let e = err("base = box(60, 20, 10)\n\
                 rib = box(2, 20, 2).move(5, 0, 10)\n\
                 s = base + rib.pattern_linear(X, 4, 10)\n\
                 r = s.edges(\"|Y\", min_z=11).fillet(3)\n");
    // T201: lists of more than 2 items follow the hint.
    let text = e.to_string();
    for x in [5, 7, 15, 17, 25, 27, 35, 37] {
        assert!(
            text.contains(&format!("({x}, 10, 12)")),
            "names the edge at x = {x}: {e}"
        );
    }
    assert!(!text.contains("more]"), "no truncated list: {e}");
    assert!(text.contains("rib"), "shows the tags: {e}");
}

/// T069 reproducer. Block 100 × 40 × 40 with a window pocket 15 deep: straight sides at
/// y = ±10, ends on radius-30 arcs around (±50, 0); walls drafted 5° about the top plane.
/// A rib 1 × 6 × 10 stands on the top wall at x -0.5..0.5, y 12..18.
/// Oracle: statement `rim` evaluates, so the 4 rim edges (2 lines, 2 arcs at
/// (±20.5741, 0, 40)) fillet with radius 2 as one group. The rib's two top lines
/// (x = ±0.5, z = 50) are 1 mm apart under a 1 mm top: radius 2 cannot fit them.
const DRAFTED_RIM: &str = "T = XY.offset(40)\n\
     blk = box(100, 40, 40).move(-50, -20, 0)\n\
     w = rect(60, 20, center=true, plane=T) - circle(30, at=[-50, 0], plane=T) - circle(30, at=[50, 0], plane=T)\n\
     p = blk.pocket(w, 15)\n\
     d = p.draft(p.faces(created_by=p) - p.faces(\"+Z\", created_by=p), 5, T)\n\
     rib = d + box(1, 6, 10).move(-0.5, 12, 40)\n\
     rim = rib.fillet(rib.edges(created_by=p, min_z=39.9), 2)\n";

#[test]
fn edges_that_work_with_their_neighbours_are_not_blamed() {
    let e = err(&format!(
        "{DRAFTED_RIM}f = rib.fillet(rib.edges(created_by=p, min_z=39.9) + \
         rib.edges(\">Z\", \"|Y\", created_by=rib), 2)\n"
    ));
    assert_eq!(e.line, 8, "{e}");
    // T201: lists of more than 2 items follow the hint.
    let text = e.to_string();
    let m = &text;
    // Culprits come before any "together" sentence; the rim arcs may only appear after it.
    let together = m.find("together").unwrap_or(m.len());
    for rib_edge in ["(-0.5, 15, 50)", "(0.5, 15, 50)"] {
        let at = m.find(rib_edge);
        assert!(
            at.is_some_and(|i| i < together),
            "names the rib edge {rib_edge} as failing: {e}"
        );
    }
    for arc in ["(20.5741, 0, 40)", "(-20.5741, 0, 40)"] {
        if let Some(i) = m.find(arc) {
            assert!(
                i > together,
                "the rim arc {arc} works with its rim and must not be blamed: {e}"
            );
        }
    }
    assert!(
        !e.hint.contains("20.5741"),
        "the hint does not tell to leave the arcs out: {e}"
    );
}

#[test]
fn edges_that_fail_only_together_are_reported_as_such() {
    // Cube 10, radius 6: one edge alone fits (faces 10 wide), all 12 together do not.
    let e = err("b = box(10, 10, 10)\nround = b.fillet(b.edges(), 6)\n");
    assert!(e.message.contains("together"), "{e}");
    assert!(e.message.contains("12 edges"), "{e}");
    assert!(e.hint.contains("created_by"), "suggests groups: {e}");
}
