//! T291 acceptance checks: the order search of a fail-together fillet tries a face group whose
//! tangent chains reach selected edges off the face (an open face group).
//!
//! Fixtures (issue #291, reduced from ModelMania 2025 P2): a slot body with Ø40 holes and
//! hook cuts. H has the hook cuts at one end, M at both (mirrored). Line 9 rounds every edge
//! the hook cuts made with R2 (H2 and M2: also the edges of the y = 0 and y = 100 faces).
//! Each fails in one call ("the edges fail only all together"). On M, rounding the 2 lines
//! where the hook cuts meet the top flat (x = ±50, z = 25) first, then the other edges, works
//! (issue Research, by hand); at the base (5e27a0d) M gets no statements. H, H2 and M2 get
//! statements at the base; their checks guard them.
//!
//! T295: each of these orders keeps radius 2 in both steps, so line 9 now gives the solid
//! itself. The checks evaluate it: one valid solid (the kernel's own check), with less volume
//! than `hooks` (material was rounded off), and the volume of the two statements of the order
//! that the error gave at 45aac07 written in place of line 9. Its first statement is the one
//! the error gave; its second selects the same edges by tag ([`HOOK_SECOND`],
//! [`WIDE_SECOND`]), which gives the volume of the error's own second statement at 45aac07 for every fixture. No
//! expected value comes from cadai's one-statement output.

use std::sync::mpsc;

use cad_kernel::testing::{set_limits_lifted, HANG_GUARD};
use cad_kernel::{Kernel, Metrics, OcctKernel};
use cad_lang::{eval, fillet_order_builds, LangError, MAX_ORDER_BUILDS};

const H: &str = "\
body = extrude(slot(150, 50, plane=XZ), -100)
center = body - cylinder(20, 100).rotate(-90, X).move(50, 0, 0)
up_wedge = extrude(polygon([[50, 0], [50, 40], [90, 40], [90, 40 * tan(30)]], plane=XZ), -41).move(0, 60, 0)
dn_wedge = extrude(polygon([[50, 0], [50, -40], [90, -40], [90, -40 * tan(30)]], plane=XZ), -41).move(0, -1, 0)
up_mid = extrude(polyline([[50, 60], [90, 60], [90, 40], [70, 40], radius_arc([50, 60], -20)]), 40)
dn_mid = extrude(polyline([[50, 40], [90, 40], [90, 60], [70, 60], radius_arc([50, 40], 20)]), -40)
hook_tool = group([up_wedge, dn_wedge, up_mid, dn_mid])
hooks = center - hook_tool
";

const M: &str = "\
body = extrude(slot(150, 50, plane=XZ), -100)
center = body - group([cylinder(20, 100).rotate(-90, X).move(50, 0, 0), cylinder(20, 100).rotate(-90, X).move(-50, 0, 0)])
up_wedge = extrude(polygon([[50, 0], [50, 40], [90, 40], [90, 40 * tan(30)]], plane=XZ), -41).move(0, 60, 0)
dn_wedge = extrude(polygon([[50, 0], [50, -40], [90, -40], [90, -40 * tan(30)]], plane=XZ), -41).move(0, -1, 0)
up_mid = extrude(polyline([[50, 60], [90, 60], [90, 40], [70, 40], radius_arc([50, 60], -20)]), 40)
dn_mid = extrude(polyline([[50, 40], [90, 40], [90, 60], [70, 60], radius_arc([50, 40], 20)]), -40)
hook_tool = group([up_wedge, dn_wedge, up_mid, dn_mid])
hooks = center - group([hook_tool, mirror(hook_tool, YZ)])
";

/// The hook edges.
const HOOK: &str = "result = hooks.edges(created_by=hook_tool).fillet(2)\n";

/// The hook edges and the edges of the y = 0 and y = 100 faces.
const WIDE: &str = "result = (hooks.edges(created_by=hook_tool) + hooks.faces(\"<Y\").edges() + hooks.faces(\">Y\").edges()).fillet(2)\n";

/// The fillet's line in every fixture.
const LINE: usize = 9;

/// One evaluation on a thread with lifted time limits, with cadai's count of order builds.
struct Run {
    out: Result<Metrics, LangError>,
    counted: usize,
}

fn run(src: &str) -> Run {
    let owned = src.to_string();
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        set_limits_lifted(Some(true));
        let before = fillet_order_builds();
        let out =
            eval(&OcctKernel, &owned).map(|m| OcctKernel.metrics(m.result()).expect("metrics"));
        let _ = tx.send(Run {
            out,
            counted: fillet_order_builds() - before,
        });
    });
    rx.recv_timeout(HANG_GUARD)
        .unwrap_or_else(|_| panic!("{src:?} did not finish in {HANG_GUARD:?}"))
}

/// The orders of "cadai tried N ways, and each fails with radius 2: a; b; c." and N.
fn tried(message: &str) -> (usize, Vec<String>) {
    let (_, rest) = message
        .split_once("cadai tried ")
        .unwrap_or_else(|| panic!("no tried list: {message}"));
    let (count, rest) = rest.split_once(" ways").expect("N ways");
    let (_, list) = rest.split_once(": ").expect("the list");
    let (list, _) = list.split_once(". ").expect("the end of the list");
    let ways = list.split("; ").map(str::to_string).collect();
    (count.parse().expect("N"), ways)
}

/// The second statement of the order for the hook edges: the hook edges still sharp on `o`.
const HOOK_SECOND: &str =
    "result = o.fillet(o.edges(created_by=hook_tool) - o.edges(created_by=o), 2)\n";

/// The second statement of the order for the hook and face edges.
const WIDE_SECOND: &str = "result = o.fillet((o.edges(created_by=hook_tool) + o.faces(\"<Y\").edges() + o.faces(\">Y\").edges()) - o.edges(created_by=o), 2)\n";

/// Line 9 of `part` + `fillet` gives one valid solid with less volume than `hooks`, and the
/// volume (to 1e-6 relative) of the order `first` (the first statement the error gave at
/// 45aac07) then `second` in place of line 9.
fn order_applied(name: &str, part: &str, fillet: &str, first: &str, second: &str) {
    let hooks = match run(&format!("{part}result = hooks\n")).out {
        Ok(m) => m,
        Err(e) => panic!("{name}: hooks: {e}"),
    };
    let steps = format!("{part}{first}\n{second}");
    let order = match run(&steps).out {
        Ok(m) => m,
        Err(e) => panic!("{name}: the order's statements fail:\n{steps}\n{e}"),
    };
    let src = format!("{part}{fillet}");
    let m = match run(&src).out {
        Ok(m) => m,
        Err(e) => panic!("{name}: line {LINE} gives no solid: {e}"),
    };
    assert!(m.valid, "{name}: not valid");
    assert_eq!(m.solids, 1, "{name}: {} solids", m.solids);
    assert!(
        m.volume < hooks.volume,
        "{name}: volume {} not below hooks {}",
        m.volume,
        hooks.volume
    );
    assert!(
        (m.volume - order.volume).abs() <= 1e-6 * order.volume,
        "{name}: volume {} vs the order's statements {}",
        m.volume,
        order.volume
    );
}

/// M: the search finds an order at the full radius, with its open face group first.
#[test]
fn m_gets_an_order_with_radius_2() {
    order_applied(
        "M",
        M,
        HOOK,
        "o = hooks.fillet(hooks.edges(min_x=-50.01, max_x=50.01, min_y=79.99, max_y=80.01, min_z=24.99, max_z=25.01), 2)",
        HOOK_SECOND,
    );
}

/// H, H2 and M2: the orders whose statements the error gave at the base.
#[test]
fn h_keeps_its_way_out() {
    order_applied(
        "H",
        H,
        HOOK,
        "o = hooks.fillet(hooks.edges(min_x=49.99, max_x=69.5, min_y=-0.01, max_y=0.01, min_z=-22.51, max_z=-11.24), 2)",
        HOOK_SECOND,
    );
}

#[test]
fn h2_keeps_its_way_out() {
    order_applied(
        "H2",
        H,
        WIDE,
        "o = hooks.fillet(hooks.edges(min_x=49.99, max_x=50.01, min_y=79.99, max_y=80.01, min_z=24.99, max_z=25.01), 2)",
        WIDE_SECOND,
    );
}

#[test]
fn m2_keeps_its_way_out() {
    order_applied(
        "M2",
        M,
        WIDE,
        "o = hooks.fillet(hooks.edges(min_x=-0.01, max_x=0.01, min_y=99.99, max_y=100.01, min_z=24.99, max_z=25.01), 2)",
        WIDE_SECOND,
    );
}

/// The search stays within its build budget, and when it ends in an error, no order is
/// listed twice.
#[test]
fn search_stays_in_budget_without_repeats() {
    for (name, part, fillet) in [
        ("H", H, HOOK),
        ("H2", H, WIDE),
        ("M", M, HOOK),
        ("M2", M, WIDE),
    ] {
        let r = run(&format!("{part}{fillet}"));
        assert!(
            r.counted <= MAX_ORDER_BUILDS,
            "{name}: {} order builds, budget {MAX_ORDER_BUILDS}",
            r.counted
        );
        let Err(e) = r.out else {
            continue;
        };
        let (count, ways) = tried(&e.message);
        assert_eq!(count, ways.len(), "{name}: N and the list: {ways:?}");
        for (i, w) in ways.iter().enumerate() {
            assert!(
                !ways[..i].contains(w),
                "{name}: `{w}` is listed twice: {ways:?}"
            );
        }
    }
}
