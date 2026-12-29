//! T245 acceptance checks: a fillet or chamfer whose edges fail only all together, and whose
//! selection falls into groups that do not touch, is rounded group after group in the same
//! statement.
//!
//! `R` is a hub along X (R40, 80 long) with a web 20 thick (one R50 top corner) on top; the
//! two selected edges are the concave lines (length 80) at y = ±10, z = √(40² − 10²) where the
//! web sides meet the hub. They share no vertex.
//!
//! Provenance:
//! - `R_SEQUENTIAL`: build123d, `tests/oracle/fillet_chain_by_chain.py` (oracle/measure.py,
//!   Gauss-Kronrod): the +y edge R50, then the −y edge of that result R50: 504427.5570593147,
//!   valid, 1 solid. build123d's one call on both edges fails ("Failed creating a fillet with
//!   radius of 50.0"). The issue gives 504427.5563862762 (BRepGProp).
//! - `SQUARE_R50` (the web with a square top; one call works on the base, 515168 in
//!   `cad eval` of 29cb0ac): analytic. The part is a prism along X, 80 long; its section is
//!   the R40 disc, the web rectangle outside it (20 × 100 − ∫₋₁₀¹⁰ √(40² − y²) dy) and two
//!   R50 round sections. A round's centre is at (y, z) = (60, √(90² − 60²)); it touches the
//!   web wall at (10, zc) and the hub at 40/90 of the centre; its section is the quadrilateral
//!   (wall foot, wall touch, centre, hub touch) less the R50 sector between the touches, less
//!   the R40 circle segment between the hub touch and the wall foot. 80 × area =
//!   515167.5113888355 (the oracle script with SQUARE=1 gives 515167.51138883445).
//! - `HOOK` (the T214 part, `fillet_blocked_corner.rs`) at R2.01: the error texts are
//!   `cad eval` of the base commit 29cb0ac with `CADAI_LIFT_TIME_LIMITS=1`. Its 18 edges form
//!   two groups that do not touch (one per corner OCCT cannot close at R2.01); the 8 edges
//!   with `min_y=0` are one group whose edges meet at that corner. Since T285 the error also
//!   names the orders cadai tried (after the cause) and gives a way out that works in place of
//!   the generic group hint ([`assert_base_with_orders`]); the rest of the text is the base's.

use std::sync::mpsc;

use cad_kernel::deadline::Scope;
use cad_kernel::testing::{inject_window_end_at, long_calls, set_limits_lifted, HANG_GUARD};
use cad_kernel::{GeomKind, Kernel, Metrics, OcctKernel};
use cad_lang::{eval, fillet_chain_steps};

const HUB: &str = "hub = cylinder(40, 80).rotate(90, axis=Y)\n";
const WEB: &str = "web = extrude(polyline([[0, 0], [80, 0], [80, 100], [50, 100], \
    radius_arc([0, 50], 50), [0, 0]], plane=XZ), 20, symmetric=true)\n";
const SQUARE_WEB: &str = "web = extrude(polyline([[0, 0], [80, 0], [80, 100], [0, 100], \
    [0, 0]], plane=XZ), 20, symmetric=true)\n";
const ROUND: &str = "body = hub + web\n\
    result = body.edges(\"|X\", created_by=web, max_z=39).fillet(50)\n";

const R_SEQUENTIAL: f64 = 504427.5570593147;
const SQUARE_R50: f64 = 515167.5113888355;

const HOOK: &str = "tube = extrude(circle(25, plane=XZ) - circle(20, plane=XZ), 100, symmetric=true)\n\
    plan = extrude(fillet2d(polygon([[0, -51], [40, -51], [40, 10], [0, 10]]), 20, at=[0, 10]), 80).move(0, 0, -40)\n\
    wedge = extrude(polygon([[0, 0], [0, -40], [69.282, -40]], plane=XZ), 120, symmetric=true)\n\
    lower = plan & wedge\n\
    upper = lower.rotate(180, X)\n\
    hook = tube - (lower + (plan & plan.rotate(180, X)) + upper)\n";

/// The base error of `HOOK` with all 18 edges at R2.01 (two groups).
const HOOK_BASE: &str = "line 7, col 51: `fillet` in `r` failed on 18 edges: every edge works \
    alone with radius 2.01; the edges fail only all together. The largest radius that works \
    here: R≈1.9. fillet(radius 2.01, 18 edges) failed: OCCT raised C++ exception: \
    BRepFilletAPI_MakeFillet did not finish. The radius is likely too large for the faces next \
    to the selected edges, or the edges meet at a corner the fillet cannot blend. Try a smaller \
    radius or fewer edges. Hint: Apply `fillet` to the edges in groups, one statement each, \
    e.g. first `part.edges(created_by=boss)`, then the rest of the result. Keep edges that meet \
    in a closed loop (a pocket rim) in one group. Selected: 18 edges [circle (radius 25) at \
    (23.8732, 10, 6.3968), line (length 40) at (21.6506, 30, 12.5), line (length 40.1803) at \
    (17.3205, 29.9098, 10), line (length 1.906) at (20.8253, 10, 12.0235), ellipse (length \
    3.101) at (18.6587, 9.9399, 10.7726), spline (length 10.4755) at (19.0982, 9.9635, \
    5.1187), and 12 more].";

/// The base error of `HOOK` with the 8 edges of one group (`min_y=0`) at R2.01.
const HALF_BASE: &str = "line 7, col 47: `fillet` in `r` failed on 8 edges: every edge works \
    alone with radius 2.01; the edges fail only all together. The largest radius that works \
    here: R≈1.9. fillet(radius 2.01, 8 edges) failed: OCCT raised C++ exception: \
    BRepFilletAPI_MakeFillet did not finish. The radius is likely too large for the faces next \
    to the selected edges, or the edges meet at a corner the fillet cannot blend. Try a smaller \
    radius or fewer edges. Hint: Apply `fillet` to the edges in groups, one statement each, \
    e.g. first `part.edges(created_by=boss)`, then the rest of the result. Keep edges that meet \
    in a closed loop (a pocket rim) in one group. Selected: 8 edges [circle (radius 25) at \
    (23.8732, 10, 6.3968), line (length 40) at (21.6506, 30, 12.5), line (length 40.1803) at \
    (17.3205, 29.9098, 10), line (length 1.906) at (20.8253, 10, 12.0235), ellipse (length \
    3.101) at (18.6587, 9.9399, 10.7726), spline (length 10.4755) at (19.0982, 9.9635, \
    5.1187), and 2 more].";

/// `e` is the base error `base` with the T285 additions: the sentence on the orders cadai
/// tried after the cause, and a hint without the generic group advice. The cause, the radius
/// note, the kernel text and the list of selected edges are the base's.
fn assert_base_with_orders(e: &str, base: &str) {
    let cause_end = "the edges fail only all together.";
    let (head, rest) = base.split_once(cause_end).expect("the base cause");
    let (details, _) = rest.split_once(" Hint: ").expect("the base hint");
    let (_, selected) = base.split_once(" Selected: ").expect("the base list");
    assert!(e.starts_with(&format!("{head}{cause_end}")), "{e}");
    assert!(e.contains(" cadai tried "), "the orders tried: {e}");
    assert!(e.contains(details), "the base details {details:?}: {e}");
    assert!(e.ends_with(&format!(" Selected: {selected}")), "{e}");
    let (_, hint) = e.split_once(" Hint: ").expect("a hint");
    assert!(!hint.contains("in groups"), "no group advice: {e}");
}

/// Evaluates `src` in a thread with lifted time limits; the metrics of the result (or the
/// error text) and the chain steps the eval made.
fn run(src: &str) -> (Result<Metrics, String>, usize) {
    let owned = src.to_string();
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        set_limits_lifted(Some(true));
        let before = fillet_chain_steps();
        let out = match eval(&OcctKernel, &owned) {
            Ok(m) => OcctKernel
                .metrics(m.result())
                .map_err(|e| format!("metrics failed: {e}")),
            Err(e) => Err(format!("{e}")),
        };
        let _ = tx.send((out, fillet_chain_steps() - before));
    });
    rx.recv_timeout(HANG_GUARD)
        .unwrap_or_else(|_| panic!("{src:?} did not finish in {HANG_GUARD:?}"))
}

fn r_src() -> String {
    format!("{HUB}{WEB}{ROUND}")
}

#[test]
fn chains_that_do_not_touch_round_in_one_statement() {
    let (m, steps) = run(&r_src());
    let m = m.unwrap_or_else(|e| panic!("{e}"));
    assert!(m.valid, "valid");
    assert_eq!(m.solids, 1, "one solid");
    assert!(
        (m.volume - R_SEQUENTIAL).abs() <= 1e-6 * R_SEQUENTIAL,
        "volume {}, expected {R_SEQUENTIAL}",
        m.volume
    );
    assert_eq!(steps, 2, "one kernel call per chain");
}

/// The faces of both steps carry the statement name: `created_by=result` selects both R50
/// faces.
#[test]
fn both_rounds_are_created_by_the_statement() {
    // `created_by=result` selects the faces tagged `result`.
    let model = eval(&OcctKernel, &r_src()).unwrap_or_else(|e| panic!("{e}"));
    let faces = OcctKernel.faces(model.result()).expect("faces");
    let own: Vec<_> = faces
        .iter()
        .filter(|f| f.tags.iter().any(|t| t == "result"))
        .collect();
    assert_eq!(own.len(), 2, "faces tagged `result`: {own:?}");
    for f in &own {
        assert_eq!(f.kind, GeomKind::Cylinder, "{f:?}");
        let r = f.radius.expect("radius");
        assert!((r - 50.0).abs() <= 1e-9, "{f:?}");
    }
    let one = own[0].center[1];
    let two = own[1].center[1];
    assert!(one * two < 0.0, "one round on each side: {own:?}");
}

/// A selection whose edges meet (one group) is not split: the statement gives the base error.
#[test]
fn connected_chains_are_not_split() {
    let src =
        format!("{HOOK}r = hook.edges(min_y=0, max_y=49.9, min_x=10).fillet(2.01)\nresult = r\n");
    let (out, steps) = run(&src);
    let e = out.expect_err("the base fails here");
    assert_base_with_orders(&e, HALF_BASE);
    assert_eq!(steps, 0, "one group: no chain steps");
}

/// Two groups that fail in turn too: the statement gives the base error, after trying.
#[test]
fn chains_that_fail_in_turn_keep_the_error() {
    let src = format!(
        "{HOOK}r = hook.edges(min_y=-49.9, max_y=49.9, min_x=10).fillet(2.01)\nresult = r\n"
    );
    let (out, steps) = run(&src);
    let e = out.expect_err("the base fails here");
    assert_base_with_orders(&e, HOOK_BASE);
    assert!(steps >= 1, "the groups are tried in turn");
}

/// A one-call fillet is unchanged: the exact analytic volume, no chain step.
#[test]
fn one_call_fillet_is_unchanged() {
    let (m, steps) = run(&format!("{HUB}{SQUARE_WEB}{ROUND}"));
    let m = m.unwrap_or_else(|e| panic!("{e}"));
    assert!(m.valid);
    assert_eq!(m.solids, 1);
    assert!(
        (m.volume - SQUARE_R50).abs() <= 1e-6 * SQUARE_R50,
        "volume {}, expected {SQUARE_R50}",
        m.volume
    );
    assert_eq!(steps, 0, "one call works: no chain step");
}

/// The chain steps run under the kernel time window: when the window ends in the user's
/// fillet (call 1), in the first diagnosis probe (call 2) or in one of the two chain steps
/// (the last two calls of an eval that succeeds), that call is stopped and no further fillet
/// runs, except the one trial at a quarter of the radius after a stop in the user's fillet
/// (T299).
#[test]
fn chain_steps_stay_in_the_time_window() {
    let src = r_src();
    set_limits_lifted(Some(true));
    let before = long_calls("fillet");
    if let Err(e) = eval(&OcctKernel, &src) {
        panic!("{e}");
    }
    let calls = long_calls("fillet") - before;
    assert!(calls >= 4, "one call, a probe and two steps: {calls} calls");
    for (nth, steps) in [(1, 0), (2, 0), (calls - 1, 1), (calls, 2)] {
        let src = src.clone();
        let (tx, rx) = mpsc::channel();
        std::thread::spawn(move || {
            set_limits_lifted(Some(true));
            let _scope = Scope::start(2 * HANG_GUARD);
            inject_window_end_at("fillet", nth as usize);
            let out = eval(&OcctKernel, &src).map(|_| ());
            let _ = tx.send((out, long_calls("fillet"), fillet_chain_steps()));
        });
        let (out, ran, started) = rx
            .recv_timeout(HANG_GUARD)
            .unwrap_or_else(|_| panic!("window end in call {nth}: the eval did not return"));
        assert!(out.is_err(), "window end in call {nth}: the eval succeeds");
        let want = if nth == 1 { 2 } else { nth };
        assert_eq!(ran, want, "window end in call {nth}: fillet calls that ran");
        assert!(
            started >= steps,
            "window end in call {nth}: {started} chain steps started"
        );
    }
}

#[test]
fn spec_states_chain_by_chain() {
    let spec = include_str!("../../../grammar/cad.ebnf");
    assert!(
        spec.contains("chain by chain") && spec.contains("do not touch"),
        "grammar/cad.ebnf does not state the chain-by-chain fallback"
    );
}
