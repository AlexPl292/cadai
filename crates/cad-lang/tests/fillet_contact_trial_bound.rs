//! T252 acceptance checks: the convex-first trial at a tangent contact (T248) runs only where
//! rounding the convex edges can remove a contact, and it stays bounded by the time window
//! that a caller sets, not by a lifted wall-clock limit.
//!
//! Provenance:
//! - `lever` is the T093 lever (`round_contact_shared_cylinder.rs`, ModelMania 2012 P2): each
//!   of its two tangent contacts (R9 boss cylinder against the concave R30 profile face) is
//!   the end of a concave selected edge. Rounding the convex edges first leaves that concave
//!   edge and its contact as they are, so a convex-first trial cannot work there. On x86_64
//!   (OCCT 7.9.3, Homebrew) the convex step of that trial (34 convex edges R2) does not end:
//!   `sample` of the hung test shows `ChFi3d_Builder::PerformMoreThreeCorner` under
//!   `two_steps`, step 1 (T252 Research).
//! - `ARM` is the T248 drafted arm (`fillet_contact_two_steps.rs`); its contacts at
//!   (47.37, ±3, 65.19) are smooth seams of the rib path where only convex selected edges end,
//!   and the convex-first trial is how T248 rounds it (two kernel calls, the last two of the
//!   eval).

use std::sync::mpsc;

use cad_kernel::deadline::Scope;
use cad_kernel::testing::{inject_window_end_at, long_calls, set_limits_lifted, HANG_GUARD};
use cad_kernel::OcctKernel;
use cad_lang::{eval, fillet_two_steps, LangError};

/// The lever of `round_contact_shared_cylinder.rs` with the R30 bottom arc and the R9 boss.
const LEVER: &str = "outline = polyline([[0, 36], [35.308424, 36.000000],\n\
    arc([73.824868, 28.284796], [106.398068, 6.329670]),\n\
    arc([107.125433, -5.498018], [95.500000, -7.794229]),\n\
    arc([88.000000, -5.784610], [80.500000, -7.794229]),\n\
    arc([72.114762, -8.118185], [67.107147, -1.384615]),\n\
    arc([56.977611, 16.786636], [37.464302, 24.000000]),\n\
    [0, 24], arc([-6, 30], [0, 36])])\n\
    body = extrude(outline, 24)\n\
    top = polyline([[-10, 16], [63, 16], arc([71.944272, 18.111456], [79, 24]), [79, 30], [-10, 30], [-10, 16]], plane=XZ)\n\
    cuttop = extrude(top, 200, symmetric=true)\n\
    cutbot = cuttop.mirror(plane(origin=[0, 0, 12], normal=Z))\n\
    boss = move(cylinder(9, 24), 76, 0, 0)\n\
    slot = move(box(60, 100, 8), 82, -50, 8)\n\
    holes = group([move(cylinder(4.5, 30), 76, 0, -2), move(cylinder(4.5, 30), 100, 0, -2)])\n\
    lever = body - cuttop - cutbot + boss - slot - holes\n\
    red = lever.edges() - lever.edges(radius=4.5) - lever.edges(\"|Y\", min_x=78, max_x=80)\n\
    result = lever.fillet(red, 2)\n";

const ARM: &str = "side = fillet2d(fillet2d(polyline([[-40, 30], [50, 30], [85, 0], [140, 0], [140, 6], [87.21, 6], [52.21, 36], [-40, 36], [-40, 30]], plane=XZ), 20, at=[85, 0]), 20, at=[50, 30])\n\
    side2 = fillet2d(fillet2d(side, 14, at=[87.21, 6]), 26, at=[52.21, 36])\n\
    slab = extrude(side2, 80).move(0, 40, 0)\n\
    plan = extrude(hull([circle(30), circle(12.5, at=[125, 0])]), 80).move(0, 0, -5)\n\
    plate = slab & plan.faces(\"#Z\").draft(4, XY.offset(-5))\n\
    body = plate + cylinder(30, 40).move(0, 0, 30) + cylinder(12.5, 20).move(125, 0, 0)\n\
    r = rib(body, [[0, 70], [34.351518475690376, 70], tangent_arc([47.36734594480975, 65.18513204730593]), [94.46265405519026, 24.81486795269407], tangent_arc([107.47848152430961, 20]), [125, 20]], 6, plane=XZ, draft=4, direction=[0, -1])\n\
    result = r.fillet(r.edges() - r.faces(\"-Z\").edges(), 2)\n";

/// Evaluates `src` on a thread with the time limits lifted; gives the outcome and the
/// two-step trials it started. Panics when the eval does not end within `HANG_GUARD`.
fn run_lifted(src: &str) -> (Result<(), LangError>, usize) {
    let owned = src.to_string();
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        set_limits_lifted(Some(true));
        let before = fillet_two_steps();
        let out = eval(&OcctKernel, &owned).map(|_| ());
        let _ = tx.send((out, fillet_two_steps() - before));
    });
    rx.recv_timeout(HANG_GUARD)
        .unwrap_or_else(|_| panic!("the eval did not end in {HANG_GUARD:?} with lifted limits"))
}

/// The lever's contacts each end a concave selected edge: no convex-first trial runs, and the
/// eval ends with lifted limits with the T093 contact error.
#[test]
fn lever_contact_makes_no_convex_first_trial() {
    let (out, tries) = run_lifted(LEVER);
    let e = out.expect_err("the lever's R2 fails at its tangent contacts");
    assert!(e.message.contains("tangent contact at ("), "{e}");
    assert_eq!(tries, 0, "no two-step trial at these contacts: {e}");
}

/// The arm still takes the convex-first trial (T248) with lifted limits.
#[test]
fn arm_contact_still_takes_the_trial() {
    let (out, tries) = run_lifted(ARM);
    if let Err(e) = out {
        panic!("the arm rounds in two steps: {e}");
    }
    assert_eq!(tries, 1, "one convex-first trial");
}

/// The trial runs under the window a caller sets: when the window ends in either of its two
/// kernel calls (the last two fillet calls of the eval), that call is stopped, no further
/// fillet runs, and the eval ends with an error, with the limits lifted.
#[test]
fn contact_trial_stays_in_the_time_window() {
    set_limits_lifted(Some(true));
    let before = long_calls("fillet");
    if let Err(e) = eval(&OcctKernel, ARM) {
        panic!("{e}");
    }
    let calls = long_calls("fillet") - before;
    assert!(calls >= 4, "one call, a probe and two steps: {calls} calls");
    for nth in [calls - 1, calls] {
        let (tx, rx) = mpsc::channel();
        std::thread::spawn(move || {
            set_limits_lifted(Some(true));
            let _scope = Scope::start(2 * HANG_GUARD);
            inject_window_end_at("fillet", nth as usize);
            let before = fillet_two_steps();
            let out = eval(&OcctKernel, ARM).map(|_| ());
            let _ = tx.send((out, long_calls("fillet"), fillet_two_steps() - before));
        });
        let (out, ran, started) = rx
            .recv_timeout(HANG_GUARD)
            .unwrap_or_else(|_| panic!("window end in call {nth}: the eval did not return"));
        assert!(out.is_err(), "window end in call {nth}: the eval succeeds");
        assert_eq!(ran, nth, "window end in call {nth}: fillet calls that ran");
        assert_eq!(started, 1, "window end in call {nth}: two-step trials");
    }
}
