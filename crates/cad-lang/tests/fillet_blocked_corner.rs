//! T214 acceptance checks: a fillet that OCCT cannot close at some corners keeps its radius,
//! and only one edge at each such corner gets a radius 1 % smaller.
//!
//! `HOOK` is a tube cut by a hook-shaped pocket (ModelMania 2025 P2 reduction). Its 18 edges
//! work alone at R2 and fail together: OCCT cannot close the corner (17.3205, 9.8197, 10),
//! and the part has the same corner turned by 180° about X.
//!
//! Provenance:
//! - `HOOK_R2`: `tests/oracle/fillet_blocked_corner.py` builds the part in build123d, fillets
//!   the same edges at the radii that OCCT can build (1.94 to 1.99, 2.05, 2.1) and
//!   interpolates the Gauss-Kronrod volumes to R2: 54599.2524, subsets of the radii within
//!   54599.2484 to 54599.2650. The issue gives 54599.2575 (six radii, STEP file of the part).
//! - The corner (analytic): the pocket floor is the plane at 30° through the X edge of the
//!   tube bore of radius 20, so x = 20·cos 30° and z = 20·sin 30°; the plan outline has an arc
//!   of radius 20 about (20, -10), so y = -10 + √(20² − (20 − x)²).
//! - The straight edges along Y: the pocket floor cuts the bore (R20) and the outside (R25)
//!   at 30°: x = R·cos 30°, z = ±R·sin 30°.
//! - The error texts: `cad eval` of the base commit ae06738 with `CADAI_LIFT_TIME_LIMITS=1`.

use std::sync::mpsc;

use cad_kernel::deadline::Scope;
use cad_kernel::fault::{Fault, Faulty};
use cad_kernel::testing::{inject_window_end_at, long_calls, set_limits_lifted, HANG_GUARD};
use cad_kernel::{EdgeJoin, GeomKind, Kernel, OcctKernel, OcctShape, RelievedFillet, SubShape};
use cad_lang::{eval, fillet_reliefs, LangError, Model};

const HOOK: &str = "tube = extrude(circle(25, plane=XZ) - circle(20, plane=XZ), 100, symmetric=true)\n\
    plan = extrude(fillet2d(polygon([[0, -51], [40, -51], [40, 10], [0, 10]]), 20, at=[0, 10]), 80).move(0, 0, -40)\n\
    wedge = extrude(polygon([[0, 0], [0, -40], [69.282, -40]], plane=XZ), 120, symmetric=true)\n\
    lower = plan & wedge\n\
    upper = lower.rotate(180, X)\n\
    hook = tube - (lower + (plan & plan.rotate(180, X)) + upper)\n";

const ROUND: &str = "r = hook.edges(min_y=-49.9, max_y=49.9, min_x=10).fillet(2)\nresult = r\n";

const HOOK_R2: f64 = 54599.2575;

/// The most kernel fillets that the search for the edges at blocked corners may make.
const MAX_CALLS: usize = 16;

/// Two rounds overlap on a rib top 5 wide.
const RIB: &str = "rib = box(40, 5, 10)\nresult = rib.edges(\">Z\").fillet(3)\n";
const RIB_BASE_ERROR: &str = "line 2, col 26: `fillet` in `result` failed on 4 edges: each edge \
    works alone, but the edges line (length 40) at (20, 0, 10) and line (length 40) at (20, 5, \
    10) fail together: they are 5 apart on the face between them, and two rounds need 2 × \
    radius = 6 there, so they overlap. The largest radius that works here: R≈2.4. Hint: Use a \
    radius below 2.5 for these edges, or leave one of them out of the selection (narrow it with \
    `min_x=`... or `created_by=`) and round it alone with a smaller radius, or not at all. \
    Selected: 4 edges [line (length 5) at (0, 2.5, 10), line (length 5) at (40, 2.5, 10), line \
    (length 40) at (20, 0, 10), line (length 40) at (20, 5, 10)].";

/// A radius too large for the faces 4 wide beside the edges.
const NARROW: &str = "b = box(30, 20, 10) - box(10, 20, 4).move(10, 0, 6)\n\
    result = b.edges(\"|Y\", min_z=9).fillet(10)\n";
const NARROW_BASE_ERROR: &str = "line 2, col 33: `fillet` in `result` failed on 2 edges: they \
    fail with radius 10 because faces beside them are narrower than the radius 10 across the \
    edge. The round must touch such a face 10 away from the edge and runs off its far edge. \
    They work with radius 3.6. The largest radius that works here: R≈3.9. Narrow faces: plane \
    face 4 wide at (10, 5, 8), plane face 4 wide at (20, 5, 8). Failing edges: 2 edges [line \
    (length 20) at (10, 10, 10) tags b, line (length 20) at (20, 10, 10) tags b]. Hint: Use a \
    radius below 4, e.g. 3.6. For the full radius (a round that runs over the far edge, like a \
    SOLIDWORKS fillet that overflows), make `b` (the statement that made such a face) reach \
    more than 10 past the edge (a taller boss, a thicker plate), `fillet` there, then cut the \
    part back to the old face (`part - box(...)` beyond it).";

/// `HOOK` at R2.01 on the base: the edges fail only all together. A radius 1 % smaller at the
/// corners is 1.9899 there, which OCCT cannot close either.
const HOOK_201_BASE_START: &str = "line 7, col 51: `fillet` in `r` failed on 18 edges: every \
    edge works alone with radius 2.01; the edges fail only all together. The largest radius \
    that works here: R≈1.9. fillet(radius 2.01, 18 edges) failed: OCCT raised C++ exception: \
    BRepFilletAPI_MakeFillet did not finish. The radius is likely too large for the faces next \
    to the selected edges, or the edges meet at a corner the fillet cannot blend. Try a \
    smaller radius or fewer edges. Hint: Apply `fillet` to the edges in groups, one statement \
    each, e.g. first `part.edges(created_by=boss)`, then the rest of the result. Keep edges \
    that meet in a closed loop (a pocket rim) in one group. Selected: 18 edges [";

fn hook_src() -> String {
    format!("{HOOK}{ROUND}")
}

fn ok(src: &str) -> Model<OcctShape> {
    eval(&OcctKernel, src).unwrap_or_else(|e| panic!("expected success for {src:?}, got: {e}"))
}

fn err<K: Kernel>(k: &K, src: &str) -> LangError {
    match eval(k, src) {
        Ok(_) => panic!("expected an error for {src:?}"),
        Err(e) => e,
    }
}

/// Runs `f` and returns its value and the number of kernel fillets the search made.
fn counted<R>(f: impl FnOnce() -> R) -> (R, usize) {
    let before = fillet_reliefs();
    let out = f();
    (out, fillet_reliefs() - before)
}

fn tagged(s: &OcctShape, tag: &str) -> Vec<SubShape> {
    let mut faces = OcctKernel.faces(s).unwrap();
    faces.retain(|f| f.tags.iter().any(|t| t == tag));
    faces
}

fn corner() -> [f64; 3] {
    let x = 20.0 * 30f64.to_radians().cos();
    [x, -10.0 + (400.0 - (20.0 - x).powi(2)).sqrt(), 10.0]
}

#[test]
fn the_blocked_corners_round_to_the_exact_volume() {
    let m = ok(&hook_src());
    let metrics = OcctKernel.metrics(m.result()).unwrap();
    assert!(metrics.valid, "result fails BRepCheck");
    assert_eq!(metrics.solids, 1);
    let v = metrics.volume;
    assert!(
        (v - HOOK_R2).abs() <= 3e-5 * HOOK_R2,
        "volume {v}, expected {HOOK_R2}"
    );
    let tol = OcctKernel.max_tolerance(m.result()).unwrap();
    assert!(tol <= 1e-3, "largest tolerance {tol}");
}

/// Every cylinder and corner sphere of the rounds has radius 2, among them the rounds along
/// the four straight edges that run in Y.
#[test]
fn all_other_rounds_have_the_requested_radius() {
    let m = ok(&hook_src());
    let rounds = tagged(m.result(), "r");
    for f in &rounds {
        if matches!(f.kind, GeomKind::Cylinder | GeomKind::Sphere) {
            let r = f.radius.expect("a cylinder or sphere has a radius");
            assert!((r - 2.0).abs() <= 1e-9, "a round of radius {r}: {f:?}");
        }
    }
    for (bore, side) in [(20.0, 1.0), (20.0, -1.0), (25.0, 1.0), (25.0, -1.0_f64)] {
        let edge = [
            bore * 30f64.to_radians().cos(),
            30.0 * side,
            bore * 0.5 * side,
        ];
        let along = rounds.iter().any(|f| {
            f.kind == GeomKind::Cylinder
                && f.bbox.min[1] < edge[1]
                && edge[1] < f.bbox.max[1]
                && f.bbox.max[1] - f.bbox.min[1] > 30.0
                && (f.center[0] - edge[0]).hypot(f.center[2] - edge[2]) <= 2.0
        });
        assert!(along, "no round of radius 2 along the edge at {edge:?}");
    }
}

/// The spline edge at a blocked corner continues tangentially into a spline edge 42.6 long.
/// The round of that one keeps radius 2 at both corners: the volume of the part in a box
/// around its middle is the one of an R2 fillet.
/// Provenance: `tests/oracle/fillet_blocked_corner.py`, "R2 in a box" (build123d volumes at
/// the radii that OCCT can build, interpolated): 455.13117 and 455.13118, subsets of the radii
/// within 5e-5. In these boxes 0.01 of radius is 0.27 mm³ (table of the script).
#[test]
fn the_round_next_to_a_relieved_edge_keeps_the_radius() {
    for place in ["3, 0, -26", "3, -14, 10"] {
        let m = ok(&format!(
            "{HOOK}{}result = r & box(11, 14, 16).move({place})\n",
            ROUND.replace("result = r\n", "")
        ));
        let v = OcctKernel.volume(m.result()).unwrap();
        assert!(
            (v - 455.13118).abs() <= 2e-3,
            "volume {v} in the box at ({place}), expected 455.13118"
        );
    }
}

#[test]
fn the_note_names_both_radii_and_the_corners() {
    let m = ok(&hook_src());
    let notes: Vec<&String> = m
        .notes
        .iter()
        .filter(|n| n.contains("rounded as"))
        .collect();
    assert_eq!(notes.len(), 1, "notes: {:?}", m.notes);
    let note = notes[0];
    assert!(note.starts_with("line 7:"), "note: {note}");
    assert!(note.contains("`r`"), "note: {note}");
    assert!(note.contains("R2 rounded as R1.98"), "note: {note}");
    assert!(!note.contains('\n'), "note is not one line: {note}");
    let [x, y, z] = corner();
    for s in [1.0, -1.0] {
        let point = format!("({x:.4}, {:.4}, {})", s * y, s * z);
        assert!(note.contains(&point), "note without {point}: {note}");
    }
    assert!(note.contains("on 2 edges"), "note: {note}");
}

/// The faces of the result are the faces of the part, without the tag, and the rounds.
#[test]
fn all_rounds_are_created_by_the_statement() {
    let before = ok(&format!("{HOOK}result = hook\n"));
    let before = OcctKernel.faces(before.result()).unwrap().len();
    let m = ok(&hook_src());
    let all = OcctKernel.faces(m.result()).unwrap().len();
    let rounds = tagged(m.result(), "r").len();
    assert!(rounds >= 18, "{rounds} faces tagged `r`, one per edge");
    assert_eq!(all - rounds, before, "faces without the tag");
}

/// The sharp edges of the reproducer's selection on `part`: the kernel call sees the same
/// edges as the statement.
fn selected(part: &OcctShape) -> Vec<usize> {
    let joins = OcctKernel.edge_joins(part).unwrap();
    let edges = OcctKernel.edges(part).unwrap();
    (0..edges.len())
        .filter(|&i| joins[i] == EdgeJoin::Sharp)
        .filter(|&i| {
            let [x, y, _] = edges[i].center;
            y.abs() <= 49.9 && x >= 10.0
        })
        .collect()
}

fn near(a: [f64; 3], b: [f64; 3]) -> bool {
    (0..3).all(|i| (a[i] - b[i]).abs() <= 1e-4)
}

/// The kernel names the corner and the three edges that meet there. With one corner closed,
/// OCCT builds a solid that is loose at the other one: the kernel names that corner instead
/// of returning the solid.
#[test]
fn the_kernel_names_a_blocked_corner_and_discards_a_loose_solid() {
    let m = ok(&format!("{HOOK}result = hook\n"));
    let part = m.result();
    let edges = selected(part);
    let run = |relieved: &[usize]| match OcctKernel
        .fillet_relieved(part, &edges, 2.0, relieved, 1.98, "r")
    {
        Ok(RelievedFillet::Blocked(b)) => b,
        Ok(RelievedFillet::Done(_)) => panic!("a solid with relieved edges {relieved:?}"),
        Err(e) => panic!("{e}"),
    };
    let [x, y, z] = corner();
    let first = run(&[]);
    let side = first.point[1].signum();
    assert!(near(first.point, [x, side * y, side * z]), "{first:?}");
    assert_eq!(first.edges.len(), 3, "{first:?}");
    let all = OcctKernel.edges(part).unwrap();
    let curve = first
        .edges
        .iter()
        .copied()
        .find(|&i| all[i].kind == GeomKind::Spline)
        .expect("a spline edge ends at the corner");
    let second = run(&[curve]);
    assert!(near(second.point, [x, -side * y, -side * z]), "{second:?}");
}

/// A result whose volume is not that of a fillet is discarded: the statement fails with the
/// error of the base.
#[test]
fn a_result_with_a_wrong_volume_is_discarded() {
    let k = Faulty {
        inner: OcctKernel,
        fault: Fault::RelievedFilletKeepsInput,
    };
    let (e, calls) = counted(|| err(&k, &hook_src()));
    assert!(
        e.message.contains("the edges fail only all together"),
        "{e}"
    );
    assert!(
        (3..=MAX_CALLS).contains(&calls),
        "{calls} kernel fillets: the wrong result was tried"
    );
}

#[test]
fn a_selection_that_fails_for_another_cause_keeps_its_error() {
    for (src, want) in [(RIB, RIB_BASE_ERROR), (NARROW, NARROW_BASE_ERROR)] {
        let (e, calls) = counted(|| err(&OcctKernel, src));
        assert_eq!(e.to_string(), want);
        assert_eq!(calls, 0, "the cause is known without a search: {src}");
    }
}

/// No radius within 1 % closes the corners: the error of the base, after a bounded search.
#[test]
fn corners_that_stay_blocked_keep_the_error() {
    let src = hook_src().replace("fillet(2)", "fillet(2.01)");
    let (e, calls) = counted(|| err(&OcctKernel, &src));
    let text = e.to_string();
    // Since T285 the error names the orders cadai tried after the cause and gives a way out
    // in place of the generic group hint; the cause, the radius note and the kernel text are
    // the base's.
    let cause_end = "the edges fail only all together.";
    let (head, rest) = HOOK_201_BASE_START
        .split_once(cause_end)
        .expect("the base cause");
    let (details, _) = rest.split_once(" Hint: ").expect("the base hint");
    assert!(text.starts_with(&format!("{head}{cause_end}")), "{text}");
    assert!(text.contains(" cadai tried "), "the orders tried: {text}");
    assert!(
        text.contains(details),
        "the base details {details:?}: {text}"
    );
    assert!(!e.hint.contains("in groups"), "no group advice: {text}");
    assert!((1..=MAX_CALLS).contains(&calls), "{calls} kernel fillets");
}

#[test]
fn the_search_makes_a_bounded_number_of_kernel_calls() {
    let (_, calls) = counted(|| ok(&hook_src()));
    assert!((3..=MAX_CALLS).contains(&calls), "{calls} kernel fillets");
    let (_, calls) = counted(|| ok("b = box(9, 9, 9)\nresult = b.edges().fillet(1)\n"));
    assert_eq!(calls, 0, "one call works: no search");
}

/// The search runs in the kernel time window: when the window ends in one of its calls, that
/// call is stopped, no further fillet runs and the eval fails.
#[test]
fn the_search_stays_in_the_time_window() {
    let src = hook_src();
    set_limits_lifted(Some(true));
    let before = long_calls("fillet");
    let (_, searched) = counted(|| ok(&src));
    let calls = (long_calls("fillet") - before) as usize;
    assert!(searched >= 3, "{searched} kernel fillets");
    // The search is the last thing the statement does.
    for nth in [calls - searched + 1, calls - 1, calls] {
        let src = src.clone();
        let (tx, rx) = mpsc::channel();
        std::thread::spawn(move || {
            set_limits_lifted(Some(true));
            let _scope = Scope::start(2 * HANG_GUARD);
            inject_window_end_at("fillet", nth);
            let out = eval(&OcctKernel, &src).map(|_| ());
            let _ = tx.send((out, long_calls("fillet") as usize));
        });
        let (out, ran) = rx
            .recv_timeout(HANG_GUARD)
            .unwrap_or_else(|_| panic!("window end in call {nth}: the eval did not return"));
        assert!(out.is_err(), "window end in call {nth}: the eval succeeds");
        assert_eq!(ran, nth, "window end in call {nth}: fillet calls that ran");
    }
}
