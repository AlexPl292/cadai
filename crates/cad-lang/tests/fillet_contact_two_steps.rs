//! T248 acceptance checks: a fillet over convex and concave edges that fails at a tangent
//! contact in one call is tried in two steps (the convex edges first, then the concave edges
//! of that result) before the tangent-contact error.
//!
//! Provenance:
//! - `ARM` (drafted arm, ModelMania 2009 P1 style; the contacts are the smooth seams of the
//!   rib path and of the plate side): build123d on cadai's STEP export of `r`
//!   (`cad export arm.cad r.step --part r`), the convex edges R2, then the concave edges of
//!   that result R2, every edge of the -Z faces left out
//!   (`tests/oracle/fillet_contact_two_steps.py`, oracle/measure.py Gauss-Kronrod):
//!   160463.75122968518, valid, 1 solid, 120 faces, 274 edges. The oracle's OCCT (OCP 8.0.1)
//!   is not cadai's (7.9.3): the corner blend patches where the rounds meet differ (face by
//!   face on both STEP files: 4 spline patches near (30.3, ±5.7, 37) and (112.4, 4.3, 7),
//!   the R30 boss torus), 0.43 mm³ = 2.7e-6 of the volume with the same topology. So the
//!   volume holds to 1e-5 and the face and edge counts exactly (a missing round changes them).
//! - `ARM` with `draft=0`: on the base (d61f7de) the one-statement fillet works.
//! - The T074 tube (a cylinder whose top line lies in the top face of a figure-eight body):
//!   the tube's edges (convex end circles, concave junction splines) R1. On the base (d61f7de)
//!   this fails with the tangent-contact error below, at line 9, col 35.

use std::sync::mpsc;

use cad_kernel::testing::HANG_GUARD;
use cad_kernel::{Kernel, Metrics, OcctKernel};
use cad_lang::{eval, fillet_two_steps, LangError};

const ARM: &str = "side = fillet2d(fillet2d(polyline([[-40, 30], [50, 30], [85, 0], [140, 0], [140, 6], [87.21, 6], [52.21, 36], [-40, 36], [-40, 30]], plane=XZ), 20, at=[85, 0]), 20, at=[50, 30])\n\
    side2 = fillet2d(fillet2d(side, 14, at=[87.21, 6]), 26, at=[52.21, 36])\n\
    slab = extrude(side2, 80).move(0, 40, 0)\n\
    plan = extrude(hull([circle(30), circle(12.5, at=[125, 0])]), 80).move(0, 0, -5)\n\
    plate = slab & plan.faces(\"#Z\").draft(4, XY.offset(-5))\n\
    body = plate + cylinder(30, 40).move(0, 0, 30) + cylinder(12.5, 20).move(125, 0, 0)\n\
    r = rib(body, [[0, 70], [34.351518475690376, 70], tangent_arc([47.36734594480975, 65.18513204730593]), [94.46265405519026, 24.81486795269407], tangent_arc([107.47848152430961, 20]), [125, 20]], 6, plane=XZ, draft=DRAFT, direction=[0, -1])\n\
    result = r.fillet(r.edges() - r.faces(\"-Z\").edges(), 2)\n";

const ARM_R2: f64 = 160463.75122968518;

const TUBE: &str = "c = 30\n\
    yc = sqrt(60 * 60 - c * c)\n\
    tx = c * 40 / 60\n\
    ty = yc * 20 / 60\n\
    outline = polyline([[tx, ty], arc([c + 20, 0], [tx, -ty]), arc([0, -(yc - 40)], [-tx, -ty]), arc([-c - 20, 0], [-tx, ty]), arc([0, yc - 40], [tx, ty])])\n\
    body = extrude(outline, 30)\n\
    tube = cylinder(13, 40).rotate(-90, X).move(0, -20, 17)\n\
    joined = body + tube\n\
    f = joined.edges(created_by=tube).fillet(1)\n";

fn arm(draft: &str) -> String {
    ARM.replace("DRAFT", draft)
}

/// The output of a program: the result's metrics and the notes.
struct Out {
    metrics: Metrics,
    notes: Vec<String>,
}

/// Evaluates in a thread with a time limit; also gives the two-step trials it made.
fn run(src: &str) -> (Result<Out, LangError>, usize) {
    let owned = src.to_string();
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        let before = fillet_two_steps();
        let out = eval(&OcctKernel, &owned).map(|m| Out {
            metrics: OcctKernel.metrics(m.result()).expect("metrics"),
            notes: m.notes,
        });
        let tries = fillet_two_steps() - before;
        let _ = tx.send((out, tries));
    });
    rx.recv_timeout(HANG_GUARD)
        .unwrap_or_else(|_| panic!("{src:?} did not finish in {HANG_GUARD:?}"))
}

fn ok(src: &str) -> (Out, usize) {
    match run(src) {
        (Ok(m), tries) => (m, tries),
        (Err(e), _) => panic!("expected success for {src:?}, got: {e}"),
    }
}

#[test]
fn drafted_arm_rounds_in_one_statement() {
    let (m, _) = ok(&arm("4"));
    let met = m.metrics;
    assert!(met.valid, "valid");
    assert_eq!(met.solids, 1, "one solid");
    assert!(
        (met.volume - ARM_R2).abs() <= 1e-5 * ARM_R2,
        "volume {}, expected {ARM_R2}",
        met.volume
    );
    assert_eq!((met.faces, met.edges), (120, 274), "faces and edges");
}

#[test]
fn the_note_says_two_steps() {
    let (m, _) = ok(&arm("4"));
    let notes: Vec<&String> = m
        .notes
        .iter()
        .filter(|n| n.contains("in two steps"))
        .collect();
    assert_eq!(notes.len(), 1, "notes: {:?}", m.notes);
    let note = notes[0];
    assert!(note.starts_with("line 8:"), "note: {note}");
    assert!(note.contains("`result`"), "note: {note}");
    assert!(note.contains("tangent contact"), "note: {note}");
    assert!(
        note.contains("the convex edges first, then the concave edges"),
        "note: {note}"
    );
}

#[test]
fn one_call_fillet_makes_no_two_step_trial() {
    let (m, tries) = ok(&arm("0"));
    assert!(m.metrics.valid);
    assert_eq!(tries, 0, "notes: {:?}", m.notes);
}

/// A tangent contact that no order helps keeps the base error, text and position.
#[test]
fn true_contact_keeps_its_error() {
    let Err(e) = run(TUBE).0 else {
        panic!("the tube touches the top face: expected an error");
    };
    assert_eq!((e.line, e.col), (9, 35), "{e}");
    assert!(
        e.message.starts_with(
            "`fillet` in `f` failed on 6 edges: the selected edges run into a tangent contact, \
             where two faces touch with the same normal (e.g. a cylinder tangent to a plane \
             face), and a fillet cannot end or pass there."
        ),
        "{e}"
    );
    assert!(
        e.to_string().contains(
            "Where: tangent contact at (0, 11.9615, 30), tangent contact at (0, -11.9615, 30)."
        ),
        "{e}"
    );
    assert!(
        e.hint.starts_with(
            "No radius helps here. Move the feature that touches off the tangency by a tiny \
             amount, e.g. `.move(0, 0, -0.001)` on the boss (against the shared normal; the \
             volume changes by a negligible amount), or make the faces cross clearly; then \
             `fillet` again."
        ),
        "{e}"
    );
}
