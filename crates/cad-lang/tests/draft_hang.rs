//! T110 acceptance checks: a draft of a crescent-shaped prism returns (a valid solid or an
//! error) instead of looping forever in OCCT's cone–cone intersection.
//!
//! Provenance of the expected volumes (analytic): the walls of reproducer A drafted by a
//! about XY are cones, so at height z, with s = z·tan(a), the section is circle(10 − s)
//! minus circle(8 + s) at distance 12. V = ∫₀⁴⁰ (π(10 − s)² − lens(10 − s, 8 + s, 12)) dz,
//! with the circle–circle lens area; Simpson's rule with 2·10⁵ steps (Python, no OCCT):
//! 3° → 7894.152634280722, 3.1° → 7819.332606284253.

use std::sync::mpsc;

use cad_kernel::testing::HANG_GUARD;
use cad_kernel::{Kernel, Metrics, OcctKernel};
use cad_lang::eval;

const CRESCENT: &str = "tool = extrude(circle(10) - circle(8, at=[12, 0]), 40)\n";
const LOBE_PLAN: &str =
    "plan = fillet2d(circle(90, at=[0, -75.125]) & circle(90, at=[0, 75.125]), 10)\n";

/// The outcome of an eval: metrics of `result`, or the error text (message + hint).
enum Outcome {
    Solid(Metrics),
    Error(String),
}

/// Evaluates in a thread with a guard against a hang: OCCT's loop on `CRESCENT` at 3° takes
/// 9.5 min (T110), longer than the guard.
fn run(src: &str) -> Outcome {
    let owned = src.to_string();
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        // The draft's own limit stops the kernel loop: keep it under the gate's switch.
        cad_kernel::testing::set_limits_lifted(Some(false));
        let out = match eval(&OcctKernel, &owned) {
            Ok(m) => match OcctKernel.metrics(m.result()) {
                Ok(metrics) => Ok(metrics),
                Err(e) => Err(format!("metrics failed: {e}")),
            },
            Err(e) => {
                assert!(!e.hint.trim().is_empty(), "error without a hint: {e}");
                Err(format!("{} Hint: {}", e.message, e.hint))
            }
        };
        let _ = tx.send(out);
    });
    match rx.recv_timeout(HANG_GUARD) {
        Ok(Ok(m)) => Outcome::Solid(m),
        Ok(Err(e)) => Outcome::Error(e),
        Err(_) => panic!("{src:?} did not finish in {HANG_GUARD:?}"),
    }
}

/// Either a valid single solid with the analytic volume, or an error that names the faces,
/// says the kernel did not finish and gives the cone way out.
fn assert_crescent(angle: f64, want: f64) {
    let src =
        format!("{CRESCENT}result = tool.draft(tool.faces(type=\"cylinder\"), {angle}, XY)\n");
    match run(&src) {
        Outcome::Solid(m) => {
            assert!(m.valid, "valid solid at {angle}°");
            assert_eq!(m.solids, 1, "one solid at {angle}°");
            let rel = (m.volume - want).abs() / want;
            assert!(
                rel < 1e-6,
                "volume at {angle}°: got {}, want {want} (rel {rel:e})",
                m.volume
            );
        }
        Outcome::Error(e) => {
            assert!(e.contains("cylinder (radius 10)"), "names the faces: {e}");
            assert!(e.contains("cylinder (radius 8)"), "names the faces: {e}");
            assert!(
                e.contains("did not finish"),
                "says the kernel did not finish: {e}"
            );
            assert!(e.contains("cone("), "gives the cone way out: {e}");
        }
    }
}

#[test]
fn crescent_draft_at_3_degrees_returns() {
    assert_crescent(3.0, 7894.152634280722);
}

#[test]
fn crescent_draft_at_3_1_degrees_returns() {
    assert_crescent(3.1, 7819.332606284253);
}

#[test]
fn lobe_draft_returns() {
    let src = format!(
        "{LOBE_PLAN}tool = extrude(plan.offset2d(-5) & rect(40, 40, center=true).move(20, 0, 0) - circle(13.5), 40)\n\
         result = tool.draft(tool.faces(type=\"cylinder\"), 3, XY)\n"
    );
    if let Outcome::Solid(m) = run(&src) {
        assert!(m.valid, "a drafted lobe is a valid solid");
    }
}

#[test]
fn two_crescent_drafts_return() {
    for angle in [2.9, 3.0, 4.0] {
        let src = format!(
            "{LOBE_PLAN}tool = extrude(plan.offset2d(-5) - circle(13.5), 40)\n\
             result = tool.draft(tool.faces(type=\"cylinder\"), {angle}, XY)\n"
        );
        if let Outcome::Solid(m) = run(&src) {
            assert!(m.valid, "a drafted pair of crescents at {angle}° is valid");
        }
    }
}

/// The way out the error gives: the drafted walls as a boolean of cones. Passes on the base
/// by design; it proves the hint.
#[test]
fn cone_way_out_gives_the_drafted_crescent() {
    let src =
        "k = 40 * tan(3)\nresult = cone(10, 10 - k, 40) - cone(8, 8 + k, 40).move(12, 0, 0)\n";
    match run(src) {
        Outcome::Solid(m) => {
            assert!(m.valid);
            assert_eq!(m.solids, 1);
            let want = 7894.152634280722;
            assert!(((m.volume - want) / want).abs() < 1e-6, "got {}", m.volume);
        }
        Outcome::Error(e) => panic!("the cone way out fails: {e}"),
    }
}
