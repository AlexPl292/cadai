//! T157 acceptance checks (language part): when the self-intersection check of a sweep,
//! loft, shell or offset2d stops on its time budget (or does not run: a helix sweep), the
//! observation carries one short note at that statement; a finished check gives none.
//!
//! No expected value is measured. The test hook `cad_kernel::set_self_check_budget` forces
//! the budget of this thread's checks; 0 s stops every check at its first progress poll.
//! Token estimate: the conservative estimator of `session.rs` (punctuation char = 1 token,
//! letter run = ceil(len/4), digit run = ceil(len/3)); criterion: note ≤ 20 tokens.

use cad_kernel::{set_self_check_budget, OcctKernel};
use cad_lang::Session;

const NOTE: &str = "self-intersection check skipped (too slow)";

fn tokens(text: &str) -> usize {
    let mut n = 0;
    let chars: Vec<char> = text.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        if c.is_whitespace() {
            i += 1;
        } else if c.is_alphabetic() || c == '_' {
            let start = i;
            while i < chars.len() && (chars[i].is_alphabetic() || chars[i] == '_') {
                i += 1;
            }
            n += (i - start).div_ceil(4);
        } else if c.is_ascii_digit() {
            let start = i;
            while i < chars.len() && chars[i].is_ascii_digit() {
                i += 1;
            }
            n += (i - start).div_ceil(3);
        } else {
            n += 1;
            i += 1;
        }
    }
    n
}

/// Observation of `src` with the check budget forced to `budget` seconds (`None`: default).
fn observe(src: &str, budget: Option<f64>) -> String {
    set_self_check_budget(budget);
    let k = OcctKernel;
    let mut s = Session::new(&k);
    let out = s.eval(src);
    set_self_check_budget(None);
    out.unwrap_or_else(|e| panic!("expected success for {src:?}, got: {e}"))
}

/// The note lines of an observation.
fn notes(obs: &str) -> Vec<&str> {
    obs.lines().filter(|l| l.contains(NOTE)).collect()
}

const ELBOW: &str = "a = box(5, 5, 5)\n\
    t = sweep(circle(2), path3d([[0, 0, 0], [0, 0, 10], arc([5 - 5 * cos(45), 0, 10 + 5 * sin(45)], [5, 0, 15]), \
    [15, 0, 15]]))\n";
const LOFT: &str = "l = loft([rect(20, 20, center=true), rect(12, 12, center=true, \
    plane=XY.offset(10)), rect(16, 16, center=true, plane=XY.offset(20))])\n";
const SHELL: &str = "b = box(40, 30, 20)\nresult = b.shell(b.faces(\">Z\"), 2)\n";
const OFFSET: &str = "result = extrude(rect(20, 20).offset2d(2), 5)\n";
const SWEEP_ADD: &str = "plate = box(20, 20, 5)\n\
    r = plate.sweep_add(circle(3, at=[10, 10], plane=XY.offset(5)), [[10, 10, 5], [10, 10, 20]])\n";
const COIL: &str = "p = plane(origin=[10, 0, 0], normal=[0, 2 * pi * 10, 5])\n\
    result = sweep(circle(0.5, plane=p), helix(5, 10, 10))\n";

#[test]
fn stopped_check_gives_one_short_note_at_the_statement() {
    let obs = observe(ELBOW, Some(0.0));
    let found = notes(&obs);
    assert_eq!(found.len(), 1, "one note expected:\n{obs}");
    assert_eq!(found[0], format!("note: line 2: {NOTE}"), "{obs}");
    assert!(
        tokens(found[0]) <= 20,
        "{} tokens: {}",
        tokens(found[0]),
        found[0]
    );
}

#[test]
fn every_checked_operation_gives_the_note_when_stopped() {
    for (op, src, line) in [
        ("loft", LOFT, 1),
        ("shell", SHELL, 2),
        ("offset2d", OFFSET, 1),
        ("sweep_add", SWEEP_ADD, 2),
    ] {
        let obs = observe(src, Some(0.0));
        assert_eq!(
            notes(&obs),
            vec![format!("note: line {line}: {NOTE}").as_str()],
            "{op}:\n{obs}"
        );
    }
}

#[test]
fn finished_check_gives_no_note() {
    for src in [ELBOW, LOFT, SHELL, OFFSET, SWEEP_ADD] {
        let obs = observe(src, None);
        assert!(
            !obs.contains("self-intersection"),
            "no note for a finished check:\n{obs}"
        );
    }
}

#[test]
fn helix_sweep_gives_the_note() {
    let obs = observe(COIL, None);
    assert_eq!(
        notes(&obs),
        vec![format!("note: line 2: {NOTE}").as_str()],
        "{obs}"
    );
}

#[test]
fn part_without_checked_operations_gives_no_note() {
    let obs = observe("result = box(1, 2, 3)\n", Some(0.0));
    assert!(!obs.contains("self-intersection"), "{obs}");
}
