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
//! The checks read the claims of the error and evaluate the statements it gives: one valid
//! solid (the kernel's own check), with less volume than `hooks` (material was rounded off).
//! No expected value comes from cadai's output.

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

/// The backticked statements of the way out (`name = ...`) after `marker` in `hint`.
fn statements_after(hint: &str, marker: &str) -> Vec<String> {
    let Some((_, rest)) = hint.split_once(marker) else {
        return Vec::new();
    };
    rest.split('`')
        .skip(1)
        .step_by(2)
        .filter(|s| s.contains(" = ") && s.contains(".fillet("))
        .map(str::to_string)
        .collect()
}

/// The radius of a `... .fillet(<edges>, r)` statement: the number before its last `)`.
fn radius_of(statement: &str) -> f64 {
    let body = statement
        .trim_end()
        .strip_suffix(')')
        .expect("ends with `)`");
    let (_, r) = body.rsplit_once(',').expect("a radius argument");
    r.trim()
        .parse()
        .unwrap_or_else(|_| panic!("radius of `{statement}`"))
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

/// The statements the error of `part` + `fillet` gives in place of line 9; each pasted gives
/// one valid solid with less volume than `hooks`. Returns the statements.
fn way_out_works(name: &str, part: &str, fillet: &str) -> Vec<String> {
    let hooks = match run(&format!("{part}result = hooks\n")).out {
        Ok(m) => m,
        Err(e) => panic!("{name}: hooks: {e}"),
    };
    let src = format!("{part}{fillet}");
    let r = run(&src);
    let e = match r.out {
        Ok(m) => panic!("{name}: line {LINE} works in one statement now: {m:?}"),
        Err(e) => e,
    };
    assert!(
        e.message.contains("the edges fail only all together"),
        "{name}: the cause: {e}"
    );
    let marker = format!("Write these statements in place of line {LINE}");
    let recipe = statements_after(&e.hint, &marker);
    assert!(
        !recipe.is_empty(),
        "{name}: statements after `{marker}`: {e}"
    );
    let last = recipe.last().expect("a statement");
    assert!(
        last.starts_with("result = "),
        "{name}: the last is `result`: {last}"
    );
    let pasted = format!("{part}{}\n", recipe.join("\n"));
    match run(&pasted).out {
        Ok(m) => {
            assert!(m.valid, "{name}: not valid:\n{pasted}");
            assert_eq!(m.solids, 1, "{name}: {} solids:\n{pasted}", m.solids);
            assert!(
                m.volume < hooks.volume,
                "{name}: volume {} not below hooks {}:\n{pasted}",
                m.volume,
                hooks.volume
            );
        }
        Err(e) => panic!("{name}: the way out fails:\n{pasted}\n{e}"),
    }
    recipe
}

/// M: the search finds an order at the full radius, with its open face group first.
#[test]
fn m_gets_an_order_with_radius_2() {
    let recipe = way_out_works("M", M, HOOK);
    assert_eq!(recipe.len(), 2, "two statements: {recipe:?}");
    for s in &recipe {
        assert_eq!(radius_of(s), 2.0, "radius 2: {s}");
    }
}

/// H, H2 and M2 keep the statements they get at the base.
#[test]
fn h_keeps_its_way_out() {
    way_out_works("H", H, HOOK);
}

#[test]
fn h2_keeps_its_way_out() {
    way_out_works("H2", H, WIDE);
}

#[test]
fn m2_keeps_its_way_out() {
    way_out_works("M2", M, WIDE);
}

/// The search stays within its build budget, and no order is listed twice.
#[test]
fn search_stays_in_budget_without_repeats() {
    for (name, part, fillet) in [
        ("H", H, HOOK),
        ("H2", H, WIDE),
        ("M", M, HOOK),
        ("M2", M, WIDE),
    ] {
        let r = run(&format!("{part}{fillet}"));
        let e = r.out.expect_err(name);
        assert!(
            r.counted <= MAX_ORDER_BUILDS,
            "{name}: {} order builds, budget {MAX_ORDER_BUILDS}",
            r.counted
        );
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
