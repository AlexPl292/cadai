//! T269 acceptance checks: the joined-later contact hint (T268) leaves out the edges of the
//! joined solid and of the shapes it shares with the round's input (a cut both had), but not
//! the edges of the named shapes that only the round's input is built from. Every edge of
//! the input carries one of those tags, so leaving them out leaves no edge to round.
//!
//! Reproducer R (ModelMania 2018 yoke, bench run 2026-12-25-1306, session `cadai-job-9831-2`):
//! the T268 geometry with the two arm extrusions named (`arm_f`, `arm_s`).
//!
//! Variant V: the slot is not named (an inline `extrude` in both `yoke` and `boss`), so no tag
//! marks the cut both share. Research (issue #269): no tag-based selection found builds V
//! (`boss` alone: sliver at the slot rims; `boss` + `yoke`: tangent contact at the boss slot
//! rims; `boss` + `arm_s` + `arm_f`: only smooth edges left). The V check asserts only that
//! the hint's selection does not stop with "no edges left".

use std::sync::mpsc;

use cad_kernel::testing::HANG_GUARD;
use cad_kernel::{Kernel, Metrics, OcctKernel};
use cad_lang::{eval, LangError};

const PARTS: &str = "front = polyline([[-19.09, 0], [19.09, 0], [24, 40], arc([0, 64], [-24, 40])], plane=XZ)\n\
    side = polyline([[-10, 0], [10, 0], [12, 70], [-12, 70]], plane=YZ)\n\
    slot = extrude(rect(22, 41, center=true, plane=XZ).move(0, 0, 19.5) + circle(11, at=[0, 40], plane=XZ), 60, symmetric=true)\n\
    arm_f = extrude(front, 30, symmetric=true)\n\
    arm_s = extrude(side, 60, symmetric=true)\n";

const SLOT: &str = "extrude(rect(22, 41, center=true, plane=XZ).move(0, 0, 19.5) + circle(11, at=[0, 40], plane=XZ), 60, symmetric=true)";

const FAIL: &str =
    "result = (body.edges(created_by=boss) - body.edges(\">Z\") - body.edges(\"|Z\")).fillet(2)\n";

fn r() -> String {
    format!(
        "{PARTS}yoke = (arm_f & arm_s) - slot\n\
         yoke_r = (yoke.edges() - yoke.edges(\"<Z\")).fillet(2)\n\
         boss = cylinder(13, 27).move(0, 0, 40) - slot\n\
         body = yoke_r + boss\n\
         {FAIL}"
    )
}

/// R's parts with the slot inline in `yoke` and `boss` (`slot` stays defined but unused).
fn v_parts() -> String {
    format!(
        "{PARTS}yoke = (arm_f & arm_s) - {SLOT}\n\
         boss = cylinder(13, 27).move(0, 0, 40) - {SLOT}\n"
    )
}

fn v() -> String {
    format!(
        "{PARTS}yoke = (arm_f & arm_s) - {SLOT}\n\
         yoke_r = (yoke.edges() - yoke.edges(\"<Z\")).fillet(2)\n\
         boss = cylinder(13, 27).move(0, 0, 40) - {SLOT}\n\
         body = yoke_r + boss\n\
         {FAIL}"
    )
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
fn run(src: &str) -> Result<Metrics, String> {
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
        Ok(out) => out,
        Err(_) => panic!("{src:?} did not finish in {HANG_GUARD:?}"),
    }
}

/// The text between the first `` ` `` after `after` and the next `` ` `` in `hint`.
fn quoted_after<'a>(hint: &'a str, after: &str) -> &'a str {
    let rest = &hint[hint
        .find(after)
        .unwrap_or_else(|| panic!("no {after:?} in {hint}"))..];
    let start = rest.find('`').expect("a quote") + 1;
    let end = start + rest[start..].find('`').expect("a closing quote");
    &rest[start..end]
}

#[test]
fn hint_does_not_leave_out_the_parts_of_the_round_input() {
    let e = err(&r());
    // `fillet` starts at column 78 of line 10 (counted with awk).
    assert_eq!((e.line, e.col), (10, 78), "{e}");
    assert!(
        e.message.contains("tangent contact"),
        "names the contact: {e}"
    );
    assert!(e.message.contains("`yoke_r`"), "names the round: {e}");
    let hint = e.hint.to_lowercase();
    assert!(
        hint.contains("`boss`") && hint.contains("after `yoke_r`"),
        "names `boss` as joined after `yoke_r`: {e}"
    );
    assert!(
        !e.hint.contains("created_by=arm_f") && !e.hint.contains("created_by=arm_s"),
        "does not leave out the edges of the parts `yoke` is built from: {e}"
    );
}

/// The program the hint spells out (the join it gives, `yoke_r`'s selection with the part it
/// adds, then the failing selection on that result) builds the part.
#[test]
fn following_the_hint_works() {
    let e = err(&r());
    let join = quoted_after(&e.hint, "rounds: ");
    let add = quoted_after(&e.hint, "(add ");
    let m = run(&format!(
        "{PARTS}yoke = (arm_f & arm_s) - slot\n\
         boss = cylinder(13, 27).move(0, 0, 40) - slot\n\
         {join}\n\
         yoke_r = (j.edges() - j.edges(\"<Z\") {add}).fillet(2)\n\
         result = (yoke_r.edges(created_by=boss) - yoke_r.edges(\">Z\") - yoke_r.edges(\"|Z\")).fillet(2)\n"
    ))
    .unwrap_or_else(|e| panic!("the hint's program fails: {e}"));
    assert!(m.valid, "valid");
    assert_eq!(m.solids, 1);
}

/// Variant V: the selection the hint gives for `yoke_r` keeps some edges (no "no edges left
/// after `-`"). Only the selection runs: the round of it fails in the kernel (see the module
/// comment), and that failure is not what this check is about.
#[test]
fn unnamed_slot_hint_selection_keeps_edges() {
    let e = err(&v());
    assert!(e.message.contains("`yoke_r`"), "names the round: {e}");
    let join = quoted_after(&e.hint, "rounds: ");
    let add = quoted_after(&e.hint, "(add ");
    let out = run(&format!(
        "{}{join}\n\
         sel = j.edges() - j.edges(\"<Z\") {add}\n\
         result = j\n",
        v_parts()
    ));
    if let Err(msg) = out {
        assert!(
            !msg.contains("no edges left"),
            "the hint's selection leaves no edge: {msg}"
        );
    }
}
