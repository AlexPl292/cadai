//! T287 acceptance checks: one order-search trial that runs too long does not end the search
//! for an order of a fail-together fillet that works.
//!
//! Fixture Q: the reduced slot rim of ModelMania 2016 P2 with the pin-hole cut (issue #287).
//! The 8 rim edges fail together with R2. build123d (OCP, on cadai's STEP of `slotted`) runs
//! every trial fillet of the search in under 0.7 s, each failing or working as in cadai
//! (issue text); in cadai one trial build that fails runs into its probe limit.
//!
//! The stop is forced: `with_order_search_stop_at(n)` makes order build `n` spin with a probe
//! call limit of 50 ms (`cad_kernel::testing::inject_probe_stop_at`). The other time limits
//! are lifted (the gate's switch): with them held, the order search's own wall-clock budget
//! (30 s) runs out on a loaded machine (four of these checks in parallel on the debug build
//! reach it at build 10), so the outcome would depend on the machine's load. The diagnosis
//! still runs in a probe; only its call limit is lifted, and the hook forces the stop.
//!
//! Build numbers (the order search's own count, `fillet_order_builds`, at the base 1f9ed5f
//! with lifted limits): build 1 is the first step of the order "the other 6 first, then the 2
//! edges on the sphere" (the six wall and floor edges), the order whose statements the base
//! gives; build 2 is its second step with R2, which fails. Build 4 is the second step of the
//! order "the 2 sphere edges first, then the other 6", and build 9 the first step of a 5-edge
//! group; both fail at the base, and neither is a step of the order the statements use.
//!
//! The checks read the claims of the error and evaluate the statements it gives (one valid
//! solid, the kernel's own check); no geometric expected value comes from cadai's output.

use std::sync::mpsc;

use cad_kernel::testing::{set_limits_lifted, HANG_GUARD};
use cad_kernel::{Kernel, Metrics, OcctKernel};
use cad_lang::{eval, fillet_order_builds, with_order_search_stop_at, LangError, MAX_ORDER_BUILDS};

const PART: &str = "\
belt = hull([circle(20), circle(14, at=[0, 44])], plane=XZ)
body = revolve(belt & rect(40, 120, at=[20, 20], plane=XZ))
cutters = cylinder(20, 40).rotate(90, axis=X).move(0, 20, 44) - box(80, 12, 80, center=true).move(0, 0, 44)
slot = box(15, 60, 30).move(-7.5, -30, -30) + (sphere(22) & box(15, 60, 60, center=true))
slotted = body - cutters - cylinder(7.5, 40).rotate(90, axis=X).move(0, 20, 44) - slot
";

const FILLET: &str =
    "result = slotted.fillet(slotted.edges(created_by=slot) & slotted.edges(created_by=body), 2)\n";

/// The line of the failing statement.
const LINE: usize = 6;

/// The statements that the base (1f9ed5f) gives for Q with lifted limits and no stop: the
/// regression reference of the issue's criterion "keeps the base statements".
const BASE_STATEMENTS: [&str; 2] = [
    "o = slotted.fillet(slotted.edges(min_x=-7.51, max_x=7.51, min_y=-17.68, max_y=17.68, min_z=-10.69, max_z=7.28), 2)",
    "result = o.fillet(o.edges(min_x=-0.01, max_x=0.01, min_y=-18.05, max_y=18.05, min_z=11.79, max_z=11.82), 1.7)",
];

fn q() -> String {
    format!("{PART}{FILLET}")
}

/// One evaluation of Q.
struct Run {
    out: Result<Metrics, LangError>,
    /// Kernel fillet builds that cadai counted for its order searches and trials.
    counted: usize,
}

/// Evaluates `src` on a new thread with lifted time limits. `stop`: order build `n` is
/// stopped.
fn run(src: &str, stop: Option<usize>) -> Run {
    let owned = src.to_string();
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        set_limits_lifted(Some(true));
        let before = fillet_order_builds();
        let go =
            || eval(&OcctKernel, &owned).map(|m| OcctKernel.metrics(m.result()).expect("metrics"));
        let out = match stop {
            Some(n) => with_order_search_stop_at(n, go),
            None => go(),
        };
        let _ = tx.send(Run {
            out,
            counted: fillet_order_builds() - before,
        });
    });
    rx.recv_timeout(HANG_GUARD)
        .unwrap_or_else(|_| panic!("{src:?} did not finish in {HANG_GUARD:?}"))
}

fn one_valid_solid(m: &Metrics, what: &str) {
    assert!(m.valid, "{what}: the result is not valid");
    assert_eq!(m.solids, 1, "{what}: {} solids", m.solids);
}

/// The backticked statements of the way out (`name = ... .fillet(...)`) after `marker`.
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

/// The `; `-separated items after `start` up to the next `. ` in `text`.
fn list_after(text: &str, start: &str) -> Vec<String> {
    let Some((_, rest)) = text.split_once(start) else {
        return Vec::new();
    };
    let end = rest.find(". ").unwrap_or(rest.len());
    rest[..end].split("; ").map(str::to_string).collect()
}

/// The ways the error says fail with radius 2.
fn failed_orders(e: &LangError) -> Vec<String> {
    list_after(&e.message, "each fails with radius 2: ")
}

/// The orders the error says ran too long.
fn slow_orders(e: &LangError) -> Vec<String> {
    list_after(&e.message, "ran too long in the kernel: ")
}

/// The search went on after the stop: the fail-together cause, no stopped-search fallback,
/// and the stopped order named as one that ran too long, not as one that fails.
fn went_on(e: &LangError, what: &str) {
    assert!(
        e.message.contains("the edges fail only all together"),
        "{what}: the cause stays: {e}"
    );
    assert!(
        !e.message.contains("stopped its search"),
        "{what}: one stopped trial ends no search: {e}"
    );
    let slow = slow_orders(e);
    assert!(
        !slow.is_empty(),
        "{what}: the stopped order is named as one that ran too long: {e}"
    );
    let failed = failed_orders(e);
    for s in &slow {
        assert!(
            !failed.contains(s),
            "{what}: the stopped order `{s}` is listed as one that fails: {e}"
        );
    }
}

/// Evaluates `PART` followed by each prefix of `statements` (the last statement of the
/// prefix is the output): each gives one valid solid.
fn each_statement_works(statements: &[String]) {
    for i in 0..statements.len() {
        let src = format!("{PART}{}\n", statements[..=i].join("\n"));
        match run(&src, None).out {
            Ok(m) => one_valid_solid(&m, &src),
            Err(e) => panic!("pasted statement {} fails:\n{src}\n{e}", i + 1),
        }
    }
}

/// A stopped step of an order that fails at the base: the search goes on, gives statements in
/// place of line 6 that work, and does not list the stopped order as failed. The search stays
/// within its build budget, and it ran builds after the stop.
fn stop_of_a_failing_order(n: usize) {
    let r = run(&q(), Some(n));
    let what = format!("stop at build {n}");
    let e = r.out.expect_err(&what);
    went_on(&e, &what);
    let marker = format!("Write these statements in place of line {LINE}");
    assert!(e.hint.contains(&marker), "{what}: `{marker}`: {e}");
    let statements = statements_after(&e.hint, &marker);
    assert!(!statements.is_empty(), "{what}: statements: {e}");
    each_statement_works(&statements);
    assert!(
        r.counted <= MAX_ORDER_BUILDS,
        "{what}: {} order builds, budget {MAX_ORDER_BUILDS}",
        r.counted
    );
    assert!(
        r.counted > n,
        "{what}: the search ran builds after the stop ({} builds)",
        r.counted
    );
}

#[test]
fn a_slow_failing_order_of_five_edges_does_not_end_the_search() {
    stop_of_a_failing_order(9);
}

#[test]
fn a_slow_second_step_of_the_sphere_edges_first_does_not_end_the_search() {
    stop_of_a_failing_order(4);
}

/// A stopped first step of the order that works: the search goes on, names that order as
/// one that ran too long and never as one that fails, gives none of the base statements, and
/// does not claim that no order works. Statements it gives for another order work (the issue
/// expected none; another order does work, and the check runs its statements).
#[test]
fn a_slow_step_of_the_working_order_is_not_called_a_failure() {
    let r = run(&q(), Some(1));
    let e = r.out.expect_err("stop at build 1");
    went_on(&e, "stop at build 1");
    let text = e.to_string();
    for s in BASE_STATEMENTS {
        assert!(!text.contains(s), "a statement of the stopped order: {e}");
    }
    // Another order may work; statements given for it must work.
    let statements = statements_after(&e.hint, &format!("in place of line {LINE}"));
    each_statement_works(&statements);
    assert!(
        !text.contains("No other order"),
        "no claim that no order works: {e}"
    );
    assert!(
        r.counted <= MAX_ORDER_BUILDS,
        "{} order builds, budget {MAX_ORDER_BUILDS}",
        r.counted
    );
}

/// Limits lifted, no stop: the base statements stay.
#[test]
fn without_a_stop_the_base_statements_stay() {
    let e = run(&q(), None).out.expect_err("Q fails with R2");
    let marker = format!("Write these statements in place of line {LINE}");
    assert_eq!(
        statements_after(&e.hint, &marker),
        BASE_STATEMENTS.map(str::to_string),
        "{e}"
    );
}
