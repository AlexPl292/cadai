//! T098 acceptance checks: a `fillet2d` error at a corner next to a curved edge names the
//! largest radius that fits there.
//!
//! Provenance (analytic, task T098 Research): the arc through (-60, 0), (-30, 24), (0, 32) has
//! centre A = (6.4, -52.25) and R = sqrt(6.4² + 84.25²). A fillet circle of radius r at the
//! corner (-60, 0) is tangent to z = 0 (centre height r) and inside the arc circle
//! (|c − A| = R − r). Its contact point on the arc reaches the arc end (0, 32) at
//! r = 32 / (1 + 84.25 / R) = 16.0230; a tangent circle exists up to (R − 52.25) / 2 = 16.121.
//! The smaller value is the limit.

use cad_kernel::{Kernel, OcctKernel};
use cad_lang::{eval, LangError};

fn front(r: f64) -> String {
    format!(
        "front = polyline([[-60, 0], arc([-30, 24], [0, 32]), [32, 0], [-60, 0]], plane=XZ).fillet2d({r}, at=[-60, 0])\n\
         part = front.extrude(10)\n"
    )
}

fn r_max() -> f64 {
    let big_r = 6.4f64.hypot(84.25);
    32.0 / (1.0 + 84.25 / big_r)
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

#[test]
fn arc_corner_error_names_the_largest_radius_that_fits() {
    let e = err(&front(20.0));
    assert_eq!((e.line, e.col), (1, 84), "error not at `fillet2d`: {e}");
    let text = format!("{} {}", e.message, e.hint);
    assert!(!text.contains("too short"), "false 'too short' reason: {e}");
    // Rounded down to 2 decimals so that the named radius fits.
    let named = format!("{:.2}", (r_max() * 100.0).floor() / 100.0);
    assert_eq!(named, "16.02");
    assert!(
        e.message.contains(&named),
        "largest radius {named} not named: {e}"
    );
}

#[test]
fn radius_just_below_the_limit_gives_a_valid_profile() {
    let src = front(r_max() - 0.05);
    let m = match eval(&OcctKernel, &src) {
        Ok(m) => m,
        Err(e) => panic!("expected success for {src:?}, got: {e}"),
    };
    let metrics = OcctKernel.metrics(m.result()).unwrap();
    assert!(metrics.valid, "invalid result for {src:?}");
}

/// Review check: the top line (-2, 20)..(0, 20) is 2 long and joins two arcs. A fillet of 3
/// fits at each of its ends alone (T098 Research probe), but two fillets cannot share it.
#[test]
fn arc_corners_sharing_a_short_line_name_the_shared_edge() {
    let e = err(
        "p = polyline([[0, 0], arc([5, 10], [0, 20]), [-2, 20], arc([-7, 10], [-2, 0]), [0, 0]]).fillet2d(3)\n\
         part = p.extrude(1)\n",
    );
    assert!(
        e.message.contains("share that edge"),
        "shared edge not named: {e}"
    );
}

#[test]
fn line_corner_with_a_short_edge_keeps_the_too_short_reason() {
    let e = err("p = rect(10, 2).fillet2d(1.5)\npart = p.extrude(1)\n");
    assert!(
        e.message.contains("too short"),
        "line-line reason changed: {e}"
    );
}
