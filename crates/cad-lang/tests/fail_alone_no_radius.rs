//! T244 acceptance checks: a fillet whose edges fail alone and for which cadai finds no
//! working radius gets the diagnosis of those edges selected alone, not "a smaller radius".
//!
//! Reproducer R (ModelMania 2013 Phase 1 shape): a hull plate with two bosses that rise
//! above the plate top, a pocket around the bosses, all pocket edges rounded R1.5. The two
//! R83 pocket rims at z = 12 end against the boss walls and fail at every radius; alone they
//! give the `end-wall` error. The way out of that error (round the rims before the bosses
//! exist, add the bosses after) gives a valid single solid.
//!
//! Whether OCCT rounds those rims alone depends on the build and the CPU (T246): since T237
//! they work alone on x86_64; on arm64 variants of R fail or work by chance. So the error
//! check forces the rim failure with the kernel fault `FilletFailsAtCurvedEndWalls`: every
//! fillet that holds a convex edge ending on a curved wall (the boss walls) fails. The end
//! walls themselves are real geometry.
//!
//! No expected value here is a number: the checks assert the message texts and validity.

use cad_kernel::fault::{Fault, Faulty};
use cad_kernel::{Kernel, OcctKernel};
use cad_lang::{eval, LangError};

const PART: &str = "b0 = circle(10)\n\
     b1 = circle(20, at=[70, 0])\n\
     plan = hull([b0, b1], radius=80)\n\
     body = extrude(plan, 12) + extrude(b0 + b1, 20)\n\
     pocketed = body.pocket((offset2d(plan, -3) - b0 - b1).move(0, 0, 12), 9)\n";

/// OCCT with the rims of R failing at every radius, as they did before T237.
const RIMS_FAIL: Faulty<OcctKernel> = Faulty {
    inner: OcctKernel,
    fault: Fault::FilletFailsAtCurvedEndWalls,
};

fn err(src: &str) -> LangError {
    err_with(&OcctKernel, src)
}

fn err_with(k: &impl Kernel, src: &str) -> LangError {
    match eval(k, src) {
        Ok(_) => panic!("expected an error for {src:?}"),
        Err(e) => e,
    }
}

#[test]
fn no_working_radius_gives_the_alone_cause_and_its_way_out() {
    let e = err_with(
        &RIMS_FAIL,
        &format!("{PART}result = pocketed.edges(created_by=pocketed).fillet(1.5)\n"),
    );
    assert_eq!((e.line, e.col), (6, 46), "at the fillet call: {e}");
    let text = e.to_string();
    assert!(
        e.message.contains("could not find a radius that works"),
        "the radius note stays: {e}"
    );
    // The cause of the two rims selected alone (`round_end_walls`).
    assert!(
        e.message
            .contains("the selected edges are open chains, and each round must end"),
        "names the end-wall cause: {e}"
    );
    assert!(
        e.hint.contains("before that wall exists"),
        "gives the end-wall way out: {e}"
    );
    assert!(
        !text.contains("smaller radius"),
        "no smaller radius advice: {e}"
    );
    // The failing edges are still listed: the two R83 rims at z = 12.
    let failing = text
        .split("Failing edges: ")
        .nth(1)
        .unwrap_or_else(|| panic!("lists the failing edges: {e}"));
    let failing = failing.split(']').next().unwrap();
    assert!(
        failing.starts_with("2 edges") && failing.matches("radius 83").count() == 2,
        "the two rims: {e}"
    );
}

#[test]
fn the_way_out_gives_a_valid_single_solid() {
    // The rims are the failing edges of R: the two R83 pocket rims at z = 12 (the R7 and
    // R17 ends of the pocket lie inside the bosses).
    let src = "b0 = circle(10)\n\
         b1 = circle(20, at=[70, 0])\n\
         plan = hull([b0, b1], radius=80)\n\
         rim = extrude(plan, 12).pocket(offset2d(plan, -3).move(0, 0, 12), 9)\n\
         rounded = rim.edges(min_z=11.5, radius=83).fillet(1.5)\n\
         result = rounded + extrude(b0 + b1, 20)\n";
    let model = eval(&OcctKernel, src).unwrap_or_else(|e| panic!("{e}"));
    let (_, part) = model
        .parts
        .iter()
        .find(|(n, _)| n == "result")
        .expect("result");
    assert_eq!(OcctKernel.solids(part).unwrap().len(), 1, "one solid");
}

#[test]
fn a_found_radius_keeps_the_smaller_radius_hint() {
    // fillet_diagnosis.rs STEP: each edge fails alone; R1 works (2r ≤ the wall height 2).
    let e = err("base = box(40, 20, 10)\n\
         s = base + box(10, 20, 2).move(0, 0, 10)\n\
         r = s.edges(\"|Y\", min_x=9).fillet(3)\n");
    assert!(
        e.message.contains("The largest radius that works here"),
        "{e}"
    );
    assert!(
        e.hint
            .contains("then the failing ones with a smaller radius"),
        "{e}"
    );
}
