//! T286 acceptance checks: the "join before the round" recipe of a fillet that runs into a
//! tangent contact at the end of an earlier round's face (T268) gives the operations as the
//! program applies them after that round: a statement cut from the part stays a cut, and a
//! cut tool is named by its own name, not by the statements it is built from.
//!
//! Reproducers (bench run 2026-12-27-0936, ModelMania 2018 phase 2, reduced on the T268 yoke):
//! G cuts a groove `notch` after the boss join, N builds `notch` from `n1 & n2`.
//!
//! Provenance of the volume check: the program's own composition. The hint's `j = ...`
//! must hold the same material as `yoke + boss - notch` in the same program (1e-9
//! relative); no value comes from cadai's output alone.

use std::sync::mpsc;

use cad_kernel::testing::HANG_GUARD;
use cad_kernel::{Kernel, Metrics, OcctKernel};
use cad_lang::{eval, LangError};

const P: &str = "front = polyline([[-19.09, 0], [19.09, 0], [24, 40], arc([0, 64], [-24, 40])], plane=XZ)\n\
    side = polyline([[-10, 0], [10, 0], [12, 70], [-12, 70]], plane=YZ)\n\
    slot = extrude(rect(22, 41, center=true, plane=XZ).move(0, 0, 19.5) + circle(11, at=[0, 40], plane=XZ), 60, symmetric=true)\n\
    yoke = (extrude(front, 30, symmetric=true) & extrude(side, 60, symmetric=true)) - slot\n\
    yoke_r = (yoke.edges() - yoke.edges(\"<Z\")).fillet(2)\n\
    boss = cylinder(13, 27).move(0, 0, 40) - slot\n";

const NOTCH: &str = "notch = cylinder(16, 4).move(0, 0, 52)\n";

const NOTCH_N: &str = "n1 = cylinder(16, 4).move(0, 0, 52)\n\
    n2 = box(40, 40, 10, center=true).move(0, 0, 54)\n\
    notch = (n1 & n2) - cylinder(1, 4).move(30, 30, 52)\n";

const FILLET: &str =
    "result = (body.edges(created_by=boss) - body.edges(\">Z\") - body.edges(\"|Z\")).fillet(2)\n";

fn g() -> String {
    format!("{P}{NOTCH}body = yoke_r + boss - notch\n{FILLET}")
}

fn n() -> String {
    format!("{P}{NOTCH_N}body = yoke_r + boss - notch\n{FILLET}")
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

/// Evaluates in a thread with a time limit.
fn metrics(src: &str) -> Metrics {
    let owned = src.to_string();
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        let out = match eval(&OcctKernel, &owned) {
            Ok(m) => OcctKernel
                .metrics(m.result())
                .map_err(|e| format!("metrics failed: {e}")),
            Err(e) => Err(format!("{e}")),
        };
        let _ = tx.send(out);
    });
    match rx.recv_timeout(HANG_GUARD) {
        Ok(Ok(m)) => m,
        Ok(Err(e)) => panic!("expected success for {src:?}, got: {e}"),
        Err(_) => panic!("{src:?} did not finish in {HANG_GUARD:?}"),
    }
}

/// The join statement of the hint: the text from "`j = " to the next `` ` ``.
fn join_of(hint: &str) -> &str {
    let start = hint
        .find("`j = ")
        .unwrap_or_else(|| panic!("no `j = ...` in {hint}"))
        + 1;
    let end = start + hint[start..].find('`').expect("a closing quote");
    &hint[start..end]
}

/// The `created_by=` names of the hint.
fn created_by(hint: &str) -> Vec<&str> {
    hint.match_indices("created_by=")
        .map(|(i, m)| {
            let rest = &hint[i + m.len()..];
            let end = rest
                .find(|c: char| !(c.is_alphanumeric() || c == '_'))
                .unwrap_or(rest.len());
            &rest[..end]
        })
        .collect()
}

fn assert_cut_recipe(e: &LangError) {
    assert!(
        e.message.contains("tangent contact"),
        "keeps the contact message: {e}"
    );
    assert_eq!(join_of(&e.hint), "j = yoke + boss - notch", "{e}");
    assert!(!e.hint.contains("+ notch"), "notch is not joined: {e}");
}

#[test]
fn a_groove_cut_after_the_join_stays_a_cut_in_the_recipe() {
    assert_cut_recipe(&err(&g()));
}

#[test]
fn the_recipe_keeps_the_designs_material() {
    let e = err(&g());
    let join = join_of(&e.hint).to_string();
    let got = metrics(&format!("{P}{NOTCH}{join}\nresult = j\n"));
    assert!(got.valid, "valid");
    assert_eq!(got.solids, 1);
    let want = metrics(&format!("{P}{NOTCH}result = yoke + boss - notch\n"));
    assert!(
        (got.volume - want.volume).abs() <= 1e-9 * want.volume,
        "{} vs {}",
        got.volume,
        want.volume
    );
}

#[test]
fn a_cut_tool_built_from_named_parts_is_named_by_its_own_name() {
    let e = err(&n());
    assert_cut_recipe(&e);
    assert!(e.hint.contains("`notch`"), "names notch: {e}");
    for op in ["n1", "n2"] {
        assert!(!e.hint.contains(&format!("`{op}`")), "names no {op}: {e}");
    }
    let by = created_by(&e.hint);
    assert!(by.contains(&"boss") && by.contains(&"notch"), "{e}");
    assert!(by.contains(&"slot"), "keeps slot: {e}");
    assert!(
        by.iter().all(|t| !["n1", "n2"].contains(t)),
        "no operand of notch: {e}"
    );
}

#[test]
fn a_difference_call_after_a_join_statement_stays_a_cut() {
    for notch in [NOTCH, NOTCH_N] {
        let e = err(&format!(
            "{P}{notch}body0 = yoke_r + boss\nbody = difference(body0, notch)\n{FILLET}"
        ));
        assert_cut_recipe(&e);
    }
}

/// `move` is no boolean: cadai cannot tell how `notch` was applied, so the hint gives the
/// generic order, not a recipe that joins it.
#[test]
fn an_unrecorded_application_gives_the_generic_order() {
    let e = err(&format!(
        "{P}{NOTCH}body = (yoke_r + boss - notch).move(0, 0, 0)\n{FILLET}"
    ));
    assert!(
        e.message.contains("tangent contact"),
        "keeps the contact message: {e}"
    );
    assert!(!e.hint.contains("+ notch"), "notch is not joined: {e}");
    assert!(!e.hint.contains("`j = "), "no join recipe: {e}");
    assert!(
        e.hint.contains("Round those edges before `yoke_r`"),
        "the generic order: {e}"
    );
}

/// Review check: a cut between the round and the join that makes none of the failing edges
/// (`hole`, through the yoke bottom) stays in the recipe, but the hint does not say it makes
/// these edges.
#[test]
fn a_cut_that_makes_no_failing_edge_is_not_named_as_their_maker() {
    let e = err(&format!(
        "{P}{NOTCH}hole = cylinder(2, 5).move(0, 0, -1)\nbody = yoke_r - hole + boss - notch\n{FILLET}"
    ));
    assert_eq!(join_of(&e.hint), "j = yoke - hole + boss - notch", "{e}");
    let maker = e
        .hint
        .find(" these edges")
        .unwrap_or_else(|| panic!("no maker sentence: {e}"));
    let sentence_start = e.hint[..maker].rfind(". ").map_or(0, |i| i + 2);
    assert!(
        !e.hint[sentence_start..maker].contains("`hole`"),
        "hole makes none of the failing edges: {e}"
    );
}
