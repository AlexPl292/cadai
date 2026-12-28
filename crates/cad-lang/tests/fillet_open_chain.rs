//! T292 acceptance checks: the order search of a fail-together fillet finds an order whose
//! first step is a single tangent chain of an open face group.
//!
//! Fixtures (issue #292, reduced from ModelMania 2025 P2): a slot body with Ø40 holes, a Ø35
//! hole across and hook cuts at both ends. T's line 10 rounds every edge the hook cuts made
//! and the edges of the y = 0 and y = 100 faces with R2; S also has two pockets and rounds
//! their edges too (line 13). Each fails in one call ("the edges fail only all together"),
//! and at the base (16676bd) the search spends its budget and gives no statements. Rounding
//! one top hook line (or the top line on y = 100) first, then the rest, works (issue, by hand
//! with the release `cad` at 16676bd).
//!
//! T295: that order keeps radius 2 in both steps, so the fillet line now gives the solid
//! itself. The checks evaluate it: one valid solid (the kernel's own check), with less volume
//! than `hooks` (material was rounded off), and the volume of the order's two statements in
//! place of the line. No expected value comes from cadai's one-statement output.

use std::sync::mpsc;

use cad_kernel::testing::{set_limits_lifted, HANG_GUARD};
use cad_kernel::{Kernel, Metrics, OcctKernel};
use cad_lang::{eval, fillet_order_builds, LangError, MAX_ORDER_BUILDS};

const T: &str = "\
body = extrude(slot(150, 50, plane=XZ), -100)
holes = body - group([cylinder(20, 100).rotate(-90, X).move(-50, 0, 0), cylinder(20, 100).rotate(-90, X).move(50, 0, 0)])
center = holes - cylinder(17.5, 100).move(0, 50, -50)
up_wedge = extrude(polygon([[50, 0], [50, 40], [90, 40], [90, 40 * tan(30)]], plane=XZ), -41).move(0, 60, 0)
dn_wedge = extrude(polygon([[50, 0], [50, -40], [90, -40], [90, -40 * tan(30)]], plane=XZ), -41).move(0, -1, 0)
up_mid = extrude(polyline([[50, 60], [90, 60], [90, 40], [70, 40], radius_arc([50, 60], -20)]), 40)
dn_mid = extrude(polyline([[50, 40], [90, 40], [90, 60], [70, 60], radius_arc([50, 40], 20)]), -40)
hook_tool = group([up_wedge, dn_wedge, up_mid, dn_mid])
hooks = center - group([hook_tool, mirror(hook_tool, YZ)])
";

const T_FILLET: &str = "result = (hooks.edges(created_by=hook_tool) + hooks.faces(\"<Y\").edges() + hooks.faces(\">Y\").edges()).fillet(2)\n";

const S: &str = "\
body = extrude(slot(150, 50, plane=XZ), -100)
holes = body - group([cylinder(20, 100).rotate(-90, X).move(-50, 0, 0), cylinder(20, 100).rotate(-90, X).move(50, 0, 0)])
prof = rect(100, 30, plane=XZ, center=true) - circle(30, at=[-50, 0], plane=XZ) - circle(30, at=[50, 0], plane=XZ)
pocket_tool = extrude(prof, -20)
cutouts = holes - group([pocket_tool, pocket_tool.move(0, 80, 0)])
center = cutouts - cylinder(17.5, 100).move(0, 50, -50)
up_wedge = extrude(polygon([[50, 0], [50, 40], [90, 40], [90, 40 * tan(30)]], plane=XZ), -41).move(0, 60, 0)
dn_wedge = extrude(polygon([[50, 0], [50, -40], [90, -40], [90, -40 * tan(30)]], plane=XZ), -41).move(0, -1, 0)
up_mid = extrude(polyline([[50, 60], [90, 60], [90, 40], [70, 40], radius_arc([50, 60], -20)]), 40)
dn_mid = extrude(polyline([[50, 40], [90, 40], [90, 60], [70, 60], radius_arc([50, 40], 20)]), -40)
hook_tool = group([up_wedge, dn_wedge, up_mid, dn_mid])
hooks = center - group([hook_tool, mirror(hook_tool, YZ)])
";

const S_FILLET: &str = "result = (hooks.edges(created_by=pocket_tool) + hooks.edges(created_by=hook_tool) + hooks.faces(\"<Y\").edges() + hooks.faces(\">Y\").edges()).fillet(2)\n";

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

/// The order's first statement on T and S: the error gave it at 45aac07 (the top line on
/// y = 100).
const FIRST: &str = "o = hooks.fillet(hooks.edges(min_x=-0.01, max_x=0.01, min_y=99.99, max_y=100.01, min_z=24.99, max_z=25.01), 2)\n";

/// The order's second statement on T: the selected edges still sharp on `o`.
const T_SECOND: &str = "result = o.fillet((o.edges(created_by=hook_tool) + o.faces(\"<Y\").edges() + o.faces(\">Y\").edges()) - o.edges(created_by=o), 2)\n";

/// The order's second statement on S.
const S_SECOND: &str = "result = o.fillet((o.edges(created_by=pocket_tool) + o.edges(created_by=hook_tool) + o.faces(\"<Y\").edges() + o.faces(\">Y\").edges()) - o.edges(created_by=o), 2)\n";

/// The fillet line of `part` + `fillet` gives one valid solid with less volume than `hooks`,
/// and the volume (to 1e-6 relative) of [`FIRST`] then `second` in place of that line. The
/// order's statements: the first is the one the error gave at 45aac07; the second selects
/// the same edges by tag, which gives the volume of the error's own second statement at
/// 45aac07 (T and S).
fn order_applied(name: &str, part: &str, fillet: &str, second: &str) {
    let hooks = match run(&format!("{part}result = hooks\n")).out {
        Ok(m) => m,
        Err(e) => panic!("{name}: hooks: {e}"),
    };
    let steps = format!("{part}{FIRST}{second}");
    let order = match run(&steps).out {
        Ok(m) => m,
        Err(e) => panic!("{name}: the order's statements fail:\n{steps}\n{e}"),
    };
    let m = match run(&format!("{part}{fillet}")).out {
        Ok(m) => m,
        Err(e) => panic!("{name}: the fillet gives no solid: {e}"),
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

#[test]
fn t_gets_an_order_with_radius_2() {
    order_applied("T", T, T_FILLET, T_SECOND);
}

#[test]
fn s_gets_an_order_with_radius_2() {
    order_applied("S", S, S_FILLET, S_SECOND);
}

/// The search stays within its build budget, and when it ends in an error, no order is
/// listed twice.
#[test]
fn search_stays_in_budget_without_repeats() {
    for (name, part, fillet) in [("T", T, T_FILLET), ("S", S, S_FILLET)] {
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
