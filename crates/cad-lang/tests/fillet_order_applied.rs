//! T295 acceptance checks: a fail-together fillet uses the order its search found when both
//! steps keep the full radius.
//!
//! Fixture H (issue #295, the T291 fixture of `fillet_open_face_group.rs`): a slot body with a
//! Ø40 hole and hook cuts at one end; line 9 rounds every edge the hook cuts made (22) with
//! R2. They fail in one call. At the base (45aac07) the error gives two statements, both R2:
//! first the 2 selected edges on the y = 0 face, then the other 20 on that result.
//!
//! Expected volume: build123d (OCP) builds that order on cadai's STEP of `hooks`
//! (`tests/oracle/hook_fillet_two_steps.py`, which also says how to run it), selecting the
//! edges and building both fillets itself; Gauss-Kronrod volume (`oracle/measure.py`).
//!
//! Fixture A (`fillet_order_loop.rs`, the slot rim of ModelMania 2016 P2): its order search
//! finds only a smaller radius for the second step (R1.7 at the base), so it stays an error.

use std::sync::mpsc;

use cad_kernel::testing::{set_limits_lifted, HANG_GUARD};
use cad_kernel::{GeomKind, Kernel, Metrics, OcctKernel};
use cad_lang::{eval, fillet_order_builds, LangError};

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

/// Line 9 of H.
const HOOK: &str = "result = hooks.edges(created_by=hook_tool).fillet(2)\n";

/// The fillet's line.
const LINE: usize = 9;

/// Volume of H's hook edges rounded R2, the 2 edges on y = 0 first: build123d (OCP 8.0) on
/// cadai's STEP of `hooks` and `hook_tool` (`tests/oracle/hook_fillet_two_steps.py`), measured
/// by `oracle/measure.py` (Gauss-Kronrod). The 6 edge orders of the second step that OCP
/// builds agree to 3.2e-7 relative.
const H_ORACLE: f64 = 554227.3105585346;

/// The order builds that the search runs on H at the base (45aac07, lifted time limits,
/// `fillet_order_builds`): its third build is the second step of the order that works.
const H_BASE_BUILDS: usize = 3;

const A_PART: &str = "\
belt = hull([circle(20), circle(14, at=[0, 44])], plane=XZ)
body = revolve(belt & rect(40, 120, at=[20, 20], plane=XZ))
cyl = cylinder(20, 20).rotate(90, axis=X).move(0, 26, 44)
cutters = group([cyl, cyl.mirror(XZ)])
tabbed = body - cutters
slot = box(15, 60, 30).move(-7.5, -30, -30) + (sphere(22).rotate(90, axis=Y) & box(15, 60, 60, center=true))
cut = tabbed - slot
rim = cut.edges(created_by=slot) & cut.edges(created_by=body)
";

/// One evaluation on a thread with lifted time limits: its metrics, the faces of its result
/// and its notes, and cadai's count of order builds.
struct Run {
    out: Result<(Metrics, Vec<cad_kernel::SubShape>, Vec<String>), LangError>,
    counted: usize,
}

fn run(src: &str) -> Run {
    let owned = src.to_string();
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        set_limits_lifted(Some(true));
        let before = fillet_order_builds();
        let out = eval(&OcctKernel, &owned).map(|m| {
            let k = OcctKernel;
            let metrics = k.metrics(m.result()).expect("metrics");
            let faces = k.faces(m.result()).expect("faces");
            (metrics, faces, m.notes.clone())
        });
        let _ = tx.send(Run {
            out,
            counted: fillet_order_builds() - before,
        });
    });
    rx.recv_timeout(HANG_GUARD)
        .unwrap_or_else(|_| panic!("{src:?} did not finish in {HANG_GUARD:?}"))
}

/// The volume of `hooks`.
fn hooks_volume() -> f64 {
    match run(&format!("{H}result = hooks\n")).out {
        Ok((m, _, _)) => m.volume,
        Err(e) => panic!("hooks: {e}"),
    }
}

/// `src` gives one valid solid with the oracle's volume (1e-6 relative), below `hooks`.
/// Returns its faces and notes.
fn oracle_solid(what: &str, src: &str) -> (Vec<cad_kernel::SubShape>, Vec<String>) {
    let (m, faces, notes) = match run(src).out {
        Ok(out) => out,
        Err(e) => panic!("{what}: no solid: {e}"),
    };
    assert!(m.valid, "{what}: not valid");
    assert_eq!(m.solids, 1, "{what}: {} solids", m.solids);
    assert!(
        (m.volume - H_ORACLE).abs() <= 1e-6 * H_ORACLE,
        "{what}: volume {} vs oracle {H_ORACLE}",
        m.volume
    );
    let hooks = hooks_volume();
    assert!(
        m.volume < hooks,
        "{what}: volume {} not below hooks {hooks}",
        m.volume
    );
    (faces, notes)
}

/// The note on line 9: the edges were rounded in two steps with the full radius, the 2
/// edges on the y = 0 face (a plane) first.
fn assert_two_step_note(what: &str, notes: &[String]) {
    let prefix = format!("line {LINE}: ");
    let found = notes.iter().any(|n| {
        n.starts_with(&prefix)
            && n.contains("two steps")
            && n.contains("R2")
            && n.contains("first the 2 edges on the plane")
            && n.contains("then the other 20")
    });
    assert!(found, "{what}: the two-step note on line {LINE}: {notes:?}");
}

/// H's line 9 gives one valid solid with the volume of the oracle's two steps, and a note.
#[test]
fn h_rounds_in_one_statement_with_the_oracle_volume() {
    let (_, notes) = oracle_solid("H", &format!("{H}{HOOK}"));
    assert_two_step_note("H", &notes);
}

/// The round faces of both steps carry the statement's tag (`created_by=result`): a radius 2
/// cylinder of the first step (within y = 0..2, beside the y = 0 face) and a face of the
/// second step (beyond y = 2).
#[test]
fn both_steps_carry_the_statement_tag() {
    let (faces, _) = oracle_solid("H", &format!("{H}{HOOK}"));
    let own: Vec<_> = faces
        .iter()
        .filter(|f| f.tags.iter().any(|t| t == "result"))
        .collect();
    let first = own.iter().any(|f| {
        f.kind == GeomKind::Cylinder
            && f.radius.is_some_and(|r| (r - 2.0).abs() <= 1e-9)
            && f.bbox.max[1] <= 2.01
    });
    assert!(first, "a first-step round tagged `result`: {own:?}");
    let second = own.iter().any(|f| f.bbox.min[1] >= 2.01);
    assert!(second, "a second-step round tagged `result`: {own:?}");
}

/// The search runs no more builds than at the base to apply the order.
#[test]
fn applying_the_order_needs_no_extra_build() {
    let r = run(&format!("{H}{HOOK}"));
    assert!(
        r.counted <= H_BASE_BUILDS,
        "{} order builds, base {H_BASE_BUILDS}",
        r.counted
    );
}

/// A fillet that is not the whole value of its statement, and one on a part with no name:
/// the order is applied too.
#[test]
fn the_order_is_applied_where_no_statement_could_be_written() {
    let moved = format!("{H}result = hooks.edges(created_by=hook_tool).fillet(2).move(0, 0, 0)\n");
    let (_, notes) = oracle_solid("moved", &moved);
    assert_two_step_note("moved", &notes);
    let unnamed =
        format!("{H}result = (center - hook_tool).edges(created_by=hook_tool).fillet(2)\n");
    let (_, notes) = oracle_solid("unnamed", &unnamed);
    assert_two_step_note("unnamed", &notes);
}

/// The `edge-features` spec says that a search order with the full radius in both steps is
/// used, with a note.
#[test]
fn the_spec_says_a_full_radius_order_is_used() {
    let spec = include_str!("../../../grammar/cad.ebnf");
    let spec: Vec<&str> = spec.split_whitespace().collect();
    let spec = spec.join(" ");
    for words in [
        "works with the full radius in both steps, the fillet uses it",
        "a note names the group rounded first",
    ] {
        assert!(spec.contains(words), "the spec says `{words}`");
    }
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

/// A: the search finds only a smaller radius, so the statement stays an error with its
/// statements to paste, one of them below R2.
#[test]
fn a_smaller_radius_stays_an_error_with_its_statements() {
    let e = match run(&format!("{A_PART}result = cut.fillet(rim, 2)\n")).out {
        Ok((m, _, notes)) => panic!("A gives a solid: {m:?} {notes:?}"),
        Err(e) => e,
    };
    assert!(
        e.message.contains("the edges fail only all together"),
        "the cause: {e}"
    );
    let marker = format!("Write these statements in place of line {LINE}");
    let recipe = statements_after(&e.hint, &marker);
    assert!(!recipe.is_empty(), "statements after `{marker}`: {e}");
    assert!(
        recipe.iter().any(|s| radius_of(s) < 2.0),
        "a statement below R2: {recipe:?}"
    );
}
