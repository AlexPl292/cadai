//! T279 acceptance checks: a failed fillet names every independent cause group it finds
//! within a counted budget of leave-out-and-retry rounds, and says whether the fillet of the
//! rest then works.
//!
//! Reproducer: a block 48 × 22 × 51 with a boss Ø26 × 16 on its top (the boss overhangs the
//! block, r 13 > half-width 11) and a step 20 × 22 × 3 cut from one end of its bottom; R2 on
//! every edge but the boss top circle. Two causes:
//! - A: the step face at x = 4 is 3 high, so the R2 rounds of its lines at (4, 0, 0) and
//!   (4, 0, 3) overlap (3 < 2 × 2, analytic).
//! - B: OCCT reports 4 faulty contours, `no starting solution`, at z = 51: the lines at
//!   (0, ±11, 51) and the arcs at (0, ±13, 51) (parameter midpoints). Provenance: OCP
//!   `BRepFilletAPI_MakeFillet` (oracle venv) on cadai's STEP export of `p`, with and
//!   without the line at (4, 0, 0) (`tests/oracle/fillet_cause_groups.py`). The edge texts
//!   are analytic (see `fillet_faulty_contours.rs`): the lines run between x = ±√48 (length
//!   2√48 = 13.8564), the arc centroids lie 13·sin α / α = 12.3262 from the axis.
//!
//! The rest of the selection is checked by evaluating it: a valid solid, no expected value
//! from cadai.

use std::sync::mpsc;

use cad_kernel::testing::{set_limits_lifted, HANG_GUARD};
use cad_kernel::{Kernel, OcctKernel};
use cad_lang::{eval, fillet_cause_rounds, with_cause_search_rounds, LangError};

const PART: &str = "\
body = box(48, 22, 51).move(-24, -11, 0)
boss = cylinder(13, 16).move(0, 0, 51)
step = box(20, 22, 3).move(4, -11, 0)
p = body + boss - step
";

const SELECTION: &str = "(p.edges() - p.edges(\">Z\"))";

fn reproducer() -> String {
    format!("{PART}result = p.fillet(p.edges() - p.edges(\">Z\"), 2)\n")
}

const PAIR: [&str; 2] = [
    "line (length 22) at (4, 0, 0)",
    "line (length 22) at (4, 0, 3)",
];

const FAULTY: [&str; 4] = [
    "line (length 13.8564) at (0, -11, 51)",
    "line (length 13.8564) at (0, 11, 51)",
    "circle (radius 13) at (0, -12.3262, 51)",
    "circle (radius 13) at (0, 12.3262, 51)",
];

/// The claim that the fillet of the rest works.
const WORKS: &str = "works (cadai ran it; the result is valid)";

/// Evaluates `src` on a thread with lifted time limits and the cause search limited to
/// `rounds` rounds (`None`: the default budget); the outcome and the search rounds it ran.
fn run(src: &str, rounds: Option<usize>) -> (Result<(), LangError>, usize) {
    let owned = src.to_string();
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        set_limits_lifted(Some(true));
        let before = fillet_cause_rounds();
        let go = || eval(&OcctKernel, &owned).map(|_| ());
        let out = match rounds {
            Some(n) => with_cause_search_rounds(n, go),
            None => go(),
        };
        let _ = tx.send((out, fillet_cause_rounds() - before));
    });
    rx.recv_timeout(HANG_GUARD)
        .unwrap_or_else(|_| panic!("{src:?} did not finish in {HANG_GUARD:?}"))
}

fn failed(src: &str, rounds: Option<usize>) -> (LangError, usize) {
    let (out, n) = run(src, rounds);
    (out.expect_err("the fillet fails"), n)
}

fn names_both_causes(e: &LangError) {
    for edge in PAIR.iter().chain(&FAULTY) {
        assert!(e.message.contains(edge), "{edge} not named: {e}");
    }
    assert!(e.message.contains("no starting solution"), "{e}");
}

/// The first argument of the fillet call in the hint (`p.fillet(<edges> - ..., 2)`).
fn rest_selection(e: &LangError) -> String {
    let start = e
        .hint
        .find("`p.fillet(<edges>")
        .unwrap_or_else(|| panic!("no fillet of the rest in the hint: {}", e.hint));
    let call = &e.hint[start + 1..];
    let call = &call[..call.find('`').expect("closing backtick")];
    let arg = call
        .strip_prefix("p.fillet(")
        .and_then(|c| c.strip_suffix(", 2)"))
        .unwrap_or_else(|| panic!("not a fillet of radius 2: {call}"));
    arg.replace("<edges>", SELECTION)
}

#[test]
fn one_error_names_both_causes_and_that_the_rest_works() {
    let (e, _) = failed(&reproducer(), None);
    // `fillet` of line 5 is at col 12 (awk index).
    assert_eq!((e.line, e.col), (5, 12), "position: {e}");
    names_both_causes(&e);
    assert!(e.message.contains(WORKS), "{e}");
    assert!(e.hint.contains("<edges>"), "hint: {}", e.hint);
}

#[test]
fn the_named_rest_is_a_valid_solid_without_both_causes() {
    let (e, _) = failed(&reproducer(), None);
    let rest = rest_selection(&e);
    // The rest, and the edges left out of the selection.
    let src =
        format!("{PART}rest = {rest}\ngone = {SELECTION} - rest\nresult = p.fillet(rest, 2)\n");
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        set_limits_lifted(Some(true));
        let out = eval(&OcctKernel, &src).map(|m| {
            let gone = m
                .selections
                .iter()
                .find(|(n, _)| n == "gone")
                .map(|(_, s)| s.items.iter().map(|i| i.center).collect::<Vec<_>>())
                .expect("gone");
            (OcctKernel.metrics(m.result()).expect("metrics"), gone)
        });
        let _ = tx.send(out.map_err(|e| format!("{e}")));
    });
    let (m, gone) = rx
        .recv_timeout(HANG_GUARD)
        .expect("the rest did not finish")
        .unwrap_or_else(|e| panic!("the rest fails: {e}\nrest: {rest}"));
    assert!(m.valid, "the rest is not a valid solid");
    assert!(m.volume > 0.0, "volume {}", m.volume);
    let near = |p: [f64; 3], q: [f64; 3]| (0..3).all(|c| (p[c] - q[c]).abs() < 1e-3);
    // Cause A: one edge of the pair is left out.
    assert!(
        gone.iter()
            .any(|&c| near(c, [4.0, 0.0, 0.0]) || near(c, [4.0, 0.0, 3.0])),
        "no edge of the pair left out: {gone:?}"
    );
    // Cause B: the faulty contours are left out (centroids, see the module comment).
    for c in [
        [0.0, -11.0, 51.0],
        [0.0, 11.0, 51.0],
        [0.0, -12.3262, 51.0],
        [0.0, 12.3262, 51.0],
    ] {
        assert!(
            gone.iter().any(|&g| near(g, c)),
            "{c:?} not left out: {gone:?}"
        );
    }
}

/// With one round, the search finds the second group and stops before it tries the rest
/// without it: the error names both groups and says that the search stopped.
#[test]
fn the_search_ends_after_its_round_budget() {
    let (e, rounds) = failed(&reproducer(), Some(1));
    assert_eq!(rounds, 1, "rounds run: {e}");
    names_both_causes(&e);
    assert!(e.message.contains("stopped"), "{e}");
    assert!(!e.message.contains(WORKS), "{e}");
    assert!(!e.hint.contains("<edges>"), "hint: {}", e.hint);
}

/// A slot 1 wide through the block adds more groups than two rounds can leave out.
#[test]
fn more_groups_than_rounds_stop_the_search() {
    let src = format!(
        "{}slot = box(1, 30, 10).move(-20, -15, 20)\nq = p - slot\n\
         result = q.fillet(q.edges() - q.edges(\">Z\"), 2)\n",
        PART
    );
    let (e, rounds) = failed(&src, Some(2));
    assert!(rounds <= 2, "rounds run: {rounds}: {e}");
    // The groups found so far are named.
    names_both_causes(&e);
    assert!(e.message.contains("stopped"), "{e}");
    assert!(!e.message.contains(WORKS), "{e}");
}

/// A peg tangent to the block side (r 5 at y = -6 touches y = -11) adds a cause that the
/// search does not find: it names the groups it found and claims nothing about the rest.
#[test]
fn a_rest_that_still_fails_is_not_claimed_to_work() {
    let src = format!(
        "{}peg = cylinder(5, 10).move(-14, -6, 51)\nq = p + peg\n\
         result = q.fillet(q.edges() - q.edges(\">Z\"), 2)\n",
        PART
    );
    let (e, _) = failed(&src, None);
    names_both_causes(&e);
    assert!(!e.message.contains(WORKS), "{e}");
    assert!(!e.hint.contains("<edges>"), "hint: {}", e.hint);
}

/// A fillet with one cause keeps its message: the step alone (the overlapping pair), and the
/// overhanging boss alone (edges that fail alone).
#[test]
fn a_single_cause_keeps_its_message() {
    let step = "body = box(48, 22, 51).move(-24, -11, 0)\n\
                step = box(20, 22, 3).move(4, -11, 0)\n\
                p = body - step\n\
                result = p.fillet(p.edges(), 2)\n";
    let (e, _) = failed(step, None);
    assert!(
        e.message.contains("each edge works alone, but the edges"),
        "{e}"
    );
    for edge in PAIR {
        assert!(e.message.contains(edge), "{edge} not named: {e}");
    }
    assert!(!e.message.contains("independent causes"), "{e}");
    assert!(!e.hint.contains("<edges>"), "hint: {}", e.hint);

    let boss = "body = box(48, 22, 51).move(-24, -11, 0)\n\
                boss = cylinder(13, 16).move(0, 0, 51)\n\
                p = body + boss\n\
                result = p.fillet(p.edges() - p.edges(\">Z\"), 2)\n";
    let (e, _) = failed(boss, None);
    assert!(!e.message.contains("independent causes"), "{e}");
    assert!(!e.hint.contains("<edges>"), "hint: {}", e.hint);
}
