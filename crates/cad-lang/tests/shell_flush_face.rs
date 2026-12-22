//! T231 acceptance checks: shell of a stepped block whose back face is flush across both
//! steps (an L-shaped plane), and an honest error where the offset cannot work.
//!
//! Provenance of expected values (cadai builds arc joins):
//! - Reproducer A (upper block 75 × 75 × 45 on the floor, lower 125 × 100 × 30, backs flush
//!   at y = 0), bottom open, t = 4. Intersection join, analytic:
//!   459375 − (117·92·26 + 67·67·15) = 112176. The arc join rounds the concave step edges of
//!   the cavity (r = 4): spandrel area 16·(1 − π/4) swept along its centroid path
//!   67·3 + 4·0.8935 (two 90° turns, centroid 4·(10 − 3π)/(12 − 3π) from the corner)
//!   = 702.43, so 111473.57. build123d `offset(kind=Kind.ARC)` gives 111473.56908997436
//!   (`oracle/measure.py`, oracle venv).
//! - Reproducer B (upper block on top of the lower one, z 30..75): intersection join
//!   628125 − (117·92·26 + 67·67·45) = 146256; the same arc deficit gives 145553.57.
//!   build123d `Kind.ARC`: 145553.56908997468.
//! - Controls, build123d `offset(kind=Kind.ARC)` via `oracle/measure.py`:
//!   upper block off the back face (y −87.5..−12.5): 111231.24451763142;
//!   upper block as wide as the lower one (125 × 75 × 45): 117774.26536187998;
//!   reproducer A with the back face `>Y` open: 140186.1000548893.

use cad_kernel::{Kernel, OcctKernel};
use cad_lang::{eval, LangError};

const LOWER: &str = "lower = box(125, 100, 30, center=false).move(-62.5, -100, 0)\n";

/// The two sphere-capped tiers of ModelMania 2004 P1, reduced. build123d `offset` fails on
/// it with both kinds, so the check asks only for an honest error.
const CAPPED: &str =
    "lower = extrude(rect(125, 100, at=[0, -50]), 60) & sphere(160).move(0, 0, -120)\n\
     upper = extrude(rect(75, 75, at=[0, -37.5]), 60) & sphere(170).move(0, 0, -120)\n";

fn stepped(upper: &str, open: &str, thickness: f64) -> String {
    format!(
        "{LOWER}upper = {upper}\nresult = (lower + upper).faces(\"{open}\").shell({thickness})\n"
    )
}

fn volume_of(src: &str) -> f64 {
    let m = eval(&OcctKernel, src).unwrap_or_else(|e| panic!("{src}\n{e}"));
    assert!(OcctKernel.is_valid(m.result()).unwrap(), "valid solid");
    assert_eq!(
        OcctKernel.metrics(m.result()).unwrap().solids,
        1,
        "one solid"
    );
    OcctKernel.volume(m.result()).unwrap()
}

fn assert_rel(got: f64, want: f64) {
    assert!(
        (got - want).abs() <= 1e-6 * want.abs(),
        "got {got}, expected {want}"
    );
}

fn err(src: &str) -> LangError {
    match eval(&OcctKernel, src) {
        Ok(_) => panic!("expected an error for {src:?}"),
        Err(e) => e,
    }
}

#[test]
fn stepped_block_with_flush_back_on_the_floor_shells() {
    let src = stepped(
        "box(75, 75, 45, center=false).move(-37.5, -75, 0)",
        "<Z",
        4.0,
    );
    assert_rel(volume_of(&src), 111473.56908997436);
}

#[test]
fn stacked_block_with_flush_back_shells() {
    let src = stepped(
        "box(75, 75, 45, center=false).move(-37.5, -75, 30)",
        "<Z",
        4.0,
    );
    assert_rel(volume_of(&src), 145553.56908997468);
}

#[test]
fn upper_block_off_the_back_face_keeps_its_shell() {
    let src = stepped(
        "box(75, 75, 45, center=false).move(-37.5, -87.5, 0)",
        "<Z",
        4.0,
    );
    assert_rel(volume_of(&src), 111231.24451763142);
}

#[test]
fn upper_block_as_wide_as_the_lower_keeps_its_shell() {
    let src = stepped(
        "box(125, 75, 45, center=false).move(-62.5, -75, 0)",
        "<Z",
        4.0,
    );
    assert_rel(volume_of(&src), 117774.26536187998);
}

#[test]
fn open_back_face_keeps_its_shell() {
    let src = stepped(
        "box(75, 75, 45, center=false).move(-37.5, -75, 0)",
        ">Y",
        4.0,
    );
    assert_rel(volume_of(&src), 140186.1000548893);
}

/// Reproducer A with R2 rounds on the vertical edges (r <= t: the shell remakes them on
/// the sharp hollow part). build123d `offset` gives no valid hollow solid here, so the check
/// asks only for one valid solid with a cavity: the hollow of the sharp part is 111473.57
/// of 459375, and R2 rounds remove less than 1000 more.
#[test]
fn rounded_stepped_block_with_flush_back_shells() {
    let src = format!(
        "{LOWER}upper = box(75, 75, 45, center=false).move(-37.5, -75, 0)\n\
         u = lower + upper\n\
         r = u.fillet(u.edges(\"|Z\"), 2)\n\
         result = r.faces(\"<Z\").shell(4)\n"
    );
    let v = volume_of(&src);
    assert!(v > 110473.0 && v < 111474.0, "hollow volume {v}");
}

#[test]
fn capped_tiers_fail_without_a_crash_text_or_a_false_cause() {
    let thin = format!("{CAPPED}result = (lower + upper).faces(\"<Z\").shell(1)\n");
    // The premise of the criterion: a thin wall fails on this part too.
    err(&thin);
    let e = err(&format!(
        "{CAPPED}result = (lower + upper).faces(\"<Z\").shell(4)\n"
    ));
    let text = e.to_string();
    assert!(!text.contains("SIGSEGV"), "no signal name: {text}");
    assert!(!text.contains("segmentation"), "no signal text: {text}");
    assert!(!text.contains("too large"), "no false cause: {text}");
    assert!(text.contains("open 1 face"), "names the open face: {text}");
    assert!(
        text.contains("before the union"),
        "gives a way forward: {text}"
    );
}
