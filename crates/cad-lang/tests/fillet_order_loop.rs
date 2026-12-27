//! T285 acceptance checks: the hints of a failed fillet do not send the agent round a loop of
//! orders that fail.
//!
//! Fixture: the reduced slot rim of ModelMania 2016 P2 (issue #285). `cut` is a revolved belt
//! with two tab cutters and a slot (box + sphere R22 ceiling); `rim` is the 8 edges where the
//! slot meets the body. Program A rounds `rim` with R2 in one statement; B rounds the 6 wall
//! and floor edges first (`walls`), then the two ceiling arcs; C rounds the ceiling arcs first
//! (`circ`), then the rest. build123d (OCP, on cadai's STEP of `cut`) fails all 8 edges with R2
//! too (issue text), so these checks expect no kernel fix: they read the claims of the error,
//! and they evaluate the way out the error gives (one valid solid, the kernel's own check). No
//! expected value comes from cadai's output.

use std::sync::mpsc;

use cad_kernel::testing::{long_calls, set_limits_lifted, HANG_GUARD};
use cad_kernel::{Kernel, Metrics, OcctKernel};
use cad_lang::{
    eval, fillet_order_builds, with_order_search_builds, LangError, EARLIER_ORDER_BUILDS,
    MAX_ORDER_BUILDS,
};

const PART: &str = "\
belt = hull([circle(20), circle(14, at=[0, 44])], plane=XZ)
body = revolve(belt & rect(40, 120, at=[20, 20], plane=XZ))
cyl = cylinder(20, 20).rotate(90, axis=X).move(0, 26, 44)
cutters = group([cyl, cyl.mirror(XZ)])
tabbed = body - cutters
slot = box(15, 60, 30).move(-7.5, -30, -30) + (sphere(22).rotate(90, axis=Y) & box(15, 60, 60, center=true))
cut = tabbed - slot
rim = cut.edges(created_by=slot) & cut.edges(created_by=body)
";

/// The line of the failing statement of A.
const A_LINE: usize = 9;

fn a() -> String {
    format!("{PART}result = cut.fillet(rim, 2)\n")
}

fn b() -> String {
    format!(
        "{PART}walls = cut.fillet(rim - cut.edges(created_by=slot, type=\"circle\", radius=18.5634), 2)\n\
         result = walls.fillet(walls.edges(created_by=slot, type=\"circle\", radius=18.5634), 2)\n"
    )
}

fn c() -> String {
    format!(
        "{PART}circ = cut.fillet(cut.edges(created_by=slot, type=\"circle\", radius=18.5634), 2)\n\
         result = circ.fillet(circ.edges(created_by=slot) & circ.edges(created_by=body), 2)\n"
    )
}

/// One evaluation on a thread with lifted time limits.
struct Run {
    out: Result<Metrics, LangError>,
    /// Kernel fillet builds that cadai counted for its order searches and trials.
    counted: usize,
    /// Kernel fillet calls of the whole evaluation (the kernel's own count).
    kernel: u64,
}

/// Evaluates `src`; with `count`, also cadai's count of order builds (the test hook) and the
/// kernel's count, and with `cap` the order searches run with that build cap.
fn run_with(src: &str, count: bool, cap: Option<usize>) -> Run {
    let owned = src.to_string();
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        set_limits_lifted(Some(true));
        let counted = if count { fillet_order_builds() } else { 0 };
        let kernel = long_calls("fillet");
        let go =
            || eval(&OcctKernel, &owned).map(|m| OcctKernel.metrics(m.result()).expect("metrics"));
        let out = match cap {
            Some(n) => with_order_search_builds(n, go),
            None => go(),
        };
        let counted = if count {
            fillet_order_builds() - counted
        } else {
            0
        };
        let _ = tx.send(Run {
            out,
            counted,
            kernel: long_calls("fillet") - kernel,
        });
    });
    rx.recv_timeout(HANG_GUARD)
        .unwrap_or_else(|_| panic!("{src:?} did not finish in {HANG_GUARD:?}"))
}

fn run(src: &str) -> Run {
    run_with(src, false, None)
}

fn counted(src: &str, cap: Option<usize>) -> Run {
    run_with(src, true, cap)
}

fn one_valid_solid(m: &Metrics, what: &str) {
    assert!(m.valid, "{what}: the result is not valid");
    assert_eq!(m.solids, 1, "{what}: {} solids", m.solids);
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

/// A: the error names the orders cadai tried and gives one way out, written as statements
/// that replace line 9; those statements give one valid solid.
#[test]
fn a_fail_together_gives_the_orders_tried_and_a_way_out_that_works() {
    let e = match run(&a()).out {
        Ok(m) => return one_valid_solid(&m, "A"),
        Err(e) => e,
    };
    assert!(
        e.message.contains("the edges fail only all together"),
        "the cause: {e}"
    );
    assert!(
        e.message.contains("cadai tried") && e.message.contains("each fails with radius 2"),
        "the orders tried and that each fails with radius 2: {e}"
    );
    assert!(
        !e.hint.contains("in groups") && !e.hint.contains("created_by=boss"),
        "no advice to try groups that cadai has seen fail: {e}"
    );
    let marker = format!("in place of line {A_LINE}");
    let recipe = statements_after(&e.hint, &marker);
    assert!(
        recipe.len() == 1 || recipe.len() == 2,
        "one or two statements after `{marker}`: {recipe:?} in {e}"
    );
    let last = recipe.last().expect("a statement");
    assert!(
        last.starts_with("result = "),
        "the last one is `result`: {last}"
    );
    if recipe.len() == 1 {
        assert!(
            radius_of(last) < 2.0,
            "one statement at a smaller radius: {last}"
        );
    } else {
        assert_eq!(
            radius_of(&recipe[0]),
            2.0,
            "the first group at 2: {recipe:?}"
        );
        assert!(
            radius_of(last) <= 2.0,
            "the second group at 2 or less: {last}"
        );
    }
    let pasted = format!("{PART}{}\n", recipe.join("\n"));
    match run(&pasted).out {
        Ok(m) => one_valid_solid(&m, &pasted),
        Err(e) => panic!("the way out fails:\n{pasted}\n{e}"),
    }
}

/// B and C: the hint does not send the agent to round the second group before the first on
/// `cut`, where that order fails (it is the other program); it says that this order fails
/// too, and it does not both name a working radius and say that no radius helps.
#[test]
fn b_and_c_do_not_send_the_agent_back_to_the_order_that_fails() {
    for (name, src, first) in [("B", b(), "walls"), ("C", c(), "circ")] {
        let e = run(&src).out.expect_err(name);
        let text = e.to_string();
        assert!(
            e.message.contains("There a face that"),
            "{name}: the earlier-round contact cause: {text}"
        );
        assert!(
            !e.hint.contains("apply `fillet` to them on `cut`")
                && !e.hint.contains(&format!("then `{first}` on `o` instead")),
            "{name}: no advice to round those edges before `{first}` on `cut`: {text}"
        );
        assert!(
            e.hint.contains(&format!("before `{first}` fails too")),
            "{name}: the hint says that this order fails too: {text}"
        );
        assert!(
            !(text.contains("The largest radius that works here")
                && text.contains("No radius helps here")),
            "{name}: a working radius and \"No radius helps here\": {text}"
        );
    }
}

/// The order search counts every kernel fillet it runs: cadai's count is the kernel's own
/// count beyond a run whose search may run no build, and it stays within the cap.
#[test]
fn the_order_search_counts_its_builds() {
    let full = counted(&a(), None);
    let none = counted(&a(), Some(0));
    assert_eq!(none.counted, 0, "no build with a cap of 0");
    assert!(
        (1..=MAX_ORDER_BUILDS).contains(&full.counted),
        "{} order builds, cap {MAX_ORDER_BUILDS}",
        full.counted
    );
    assert_eq!(
        full.kernel - none.kernel,
        full.counted as u64,
        "every extra kernel fillet is counted"
    );
    let e = none.out.expect_err("A fails with a cap of 0");
    assert!(
        e.message.contains("the edges fail only all together"),
        "the cause stays: {e}"
    );
    assert!(
        !e.hint.contains("in place of line"),
        "no way out without a build that ran it: {e}"
    );
    for (name, src) in [("B", b()), ("C", c())] {
        let full = counted(&src, None);
        let none = counted(&src, Some(0));
        assert_eq!(none.counted, 0, "{name}: no build with a cap of 0");
        assert!(
            (1..=EARLIER_ORDER_BUILDS).contains(&full.counted),
            "{name}: {} order builds, cap {EARLIER_ORDER_BUILDS}",
            full.counted
        );
        assert_eq!(
            full.kernel - none.kernel,
            full.counted as u64,
            "{name}: every extra kernel fillet is counted"
        );
        let e = none.out.expect_err(name);
        assert!(e.message.contains("There a face that"), "{name}: {e}");
    }
}
