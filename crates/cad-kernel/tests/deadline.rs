//! T138 acceptance checks: one time limit for every long kernel operation.
//!
//! Hang case: build123d #1354 (https://github.com/gumyr/build123d/issues/1354), a loft
//! through the faces of two fused spheres. The faces come from the oracle
//! (`tests/oracle/sphere_union_faces.py`, data `tests/data/sphere_union_face_{1,2}.step`).
//! In the oracle (build123d 0.14.0, OCP) `loft(Sphere(1) + Pos(1, 1, 1) * Sphere(1))` was
//! killed by `timeout 30` (exit 124); a C++ probe of the same `BRepOffsetAPI_ThruSections`
//! on Homebrew OCCT 7.9.3 (cadai's kernel) was also killed after 30 s.
//!
//! The other operations have no known small hang input; `testing::inject_hang` makes the
//! next call of one operation spin inside its deadline guard, as a kernel loop would.

use std::path::{Path, PathBuf};
use std::sync::mpsc;
use std::time::{Duration, Instant};

use cad_kernel::deadline::{self, Scope};
use cad_kernel::{testing, Kernel, KernelError, OcctKernel, PathSegment, Plane, ProfileOp};

const K: OcctKernel = OcctKernel;

const XY: Plane = Plane {
    origin: [0.0, 0.0, 0.0],
    x_dir: [1.0, 0.0, 0.0],
    normal: [0.0, 0.0, 1.0],
};

const XZ: Plane = Plane {
    origin: [0.0, 0.0, 0.0],
    x_dir: [1.0, 0.0, 0.0],
    normal: [0.0, -1.0, 0.0],
};

/// Margin over the limit for the stop: the watchdog signals every 50 ms, the jump and the
/// cleanup take a few more.
const MARGIN: Duration = Duration::from_secs(3);

fn data(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/data")
        .join(name)
}

fn tmp(name: &str) -> PathBuf {
    let d = Path::new(env!("CARGO_TARGET_TMPDIR")).join("deadline");
    std::fs::create_dir_all(&d).unwrap();
    d.join(name)
}

/// Runs `f` on a new thread and waits at most `wait` for it. Returns its value and how long
/// it ran.
fn within<T: Send + 'static>(
    what: &str,
    wait: Duration,
    f: impl FnOnce() -> T + Send + 'static,
) -> (T, Duration) {
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        let t = Instant::now();
        let out = f();
        let _ = tx.send((out, t.elapsed()));
    });
    rx.recv_timeout(wait)
        .unwrap_or_else(|_| panic!("{what} did not return within {wait:?}"))
}

/// The error of a stopped operation names it, says it did not finish, names the limit and
/// the elapsed time, and gives a way out.
fn assert_deadline_error(op: &str, e: &KernelError, limit_text: &str) {
    assert!(e.is_deadline(), "{op}: not a deadline error: {e}");
    let m = &e.message;
    assert!(m.contains(&format!("`{op}`")), "{op}: op not named: {m}");
    assert!(m.contains("did not finish"), "{op}: {m}");
    assert!(
        m.contains(limit_text),
        "{op}: limit {limit_text} not named: {m}"
    );
    assert!(
        m.contains("stopped after"),
        "{op}: elapsed time not named: {m}"
    );
    assert!(m.contains("Way out:"), "{op}: no way out: {m}");
}

#[test]
fn loft_through_fused_sphere_faces_stops_at_the_limit() {
    let limit = Duration::from_secs(2);
    let (out, took) = within("the #1354 loft", limit + MARGIN, move || {
        let _scope = Scope::start(limit);
        let a = K.import_step(&data("sphere_union_face_1.step")).unwrap();
        let b = K.import_step(&data("sphere_union_face_2.step")).unwrap();
        K.loft(&[&a, &b], false).map(|_| ())
    });
    let e = out.expect_err("the loft must stop with an error");
    assert_deadline_error("loft", &e, "2 s");
    assert!(took >= limit, "stopped before the limit ({took:?}): {e}");
}

/// Builds the inputs of `op` and calls it once, with a hang injected into that call. The
/// inputs use no long operation: the STEP lock is process-wide, so a STEP write here would
/// wait for the hung `STEP export` of another thread and spend this thread's window.
/// `step` is a STEP file of a cube, written before the windows.
fn hung_call(op: &'static str, step: &Path) -> Result<(), KernelError> {
    let cube = K.make_box(10.0, 10.0, 10.0)?;
    let rod = K.translate(&K.make_cylinder(2.0, 20.0)?, [5.0, 5.0, -5.0])?;
    let disk = K.make_circle_profile(&XY, [0.0, 0.0], 3.0)?;
    let disk2 = K.make_circle_profile(&XY, [2.0, 0.0], 3.0)?;
    let side = K.make_circle_profile(&XZ, [10.0, 0.0], 2.0)?;
    let up = Plane {
        origin: [0.0, 0.0, 5.0],
        ..XY
    };
    let top = K.make_circle_profile(&up, [0.0, 0.0], 2.0)?;
    testing::inject_hang(op);
    match op {
        "union" => K.union(&cube, &rod).map(|_| ()),
        "difference" => K.difference(&cube, &rod).map(|_| ()),
        "intersection" => K.intersection(&cube, &rod).map(|_| ()),
        "fillet" => K.fillet(&cube, &[0], 1.0, "").map(|_| ()),
        "chamfer" => K.chamfer(&cube, &[0], 1.0, "").map(|_| ()),
        "shell" => K.shell(&cube, &[0], 1.0, "").map(|_| ()),
        "offset2d" => K.offset_profile(&disk, 1.0, true).map(|_| ()),
        "fillet2d" => {
            let sq = K.make_profile(
                &XY,
                [0.0, 0.0],
                &[
                    cad_kernel::Segment::Line([4.0, 0.0]),
                    cad_kernel::Segment::Line([4.0, 4.0]),
                    cad_kernel::Segment::Line([0.0, 4.0]),
                    cad_kernel::Segment::Line([0.0, 0.0]),
                ],
            )?;
            K.fillet_profile(&sq, 1.0, &[]).map(|_| ())
        }
        "profile boolean" => K
            .profile_boolean(&disk, &disk2, ProfileOp::Union)
            .map(|_| ()),
        "extrude" => K.extrude(&disk, [0.0, 0.0, 5.0]).map(|_| ()),
        "revolve" => K
            .revolve(&side, [0.0; 3], [0.0, 0.0, 1.0], 360.0)
            .map(|_| ()),
        "sweep" => K
            .sweep(&disk, [0.0; 3], &[PathSegment::Line([0.0, 0.0, 10.0])])
            .map(|_| ()),
        "loft" => K.loft(&[&disk, &top], false).map(|_| ()),
        "draft" => K
            .draft(&cube, &[0], 3.0, &XY, [0.0, 0.0, 1.0], "")
            .map(|_| ()),
        "STEP export" => K.export_step(&cube, &tmp("hung_export.step")),
        "STEP import" => K.import_step(step).map(|_| ()),
        "mesh" => K.mesh(&cube, 0.1).map(|_| ()),
        other => panic!("no call for `{other}`"),
    }
}

#[test]
fn every_long_operation_stops_at_the_limit() {
    let limit = Duration::from_secs(1);
    let step = tmp("cube.step");
    K.export_step(&K.make_box(10.0, 10.0, 10.0).unwrap(), &step)
        .unwrap();
    // All operations at once, each on its own thread: the limit is per thread.
    let waits: Vec<_> = deadline::OPS
        .iter()
        .map(|&op| {
            let (tx, rx) = mpsc::channel();
            let step = step.clone();
            std::thread::spawn(move || {
                let _scope = Scope::start(limit);
                let t = Instant::now();
                let out = hung_call(op, &step);
                let _ = tx.send((out, t.elapsed()));
            });
            (op, rx)
        })
        .collect();
    for (op, rx) in waits {
        let (out, took) = rx
            .recv_timeout(limit + MARGIN + Duration::from_secs(5))
            .unwrap_or_else(|_| panic!("`{op}` did not return"));
        let e = out.expect_err(op);
        assert_deadline_error(op, &e, "1 s");
        assert!(took < limit + MARGIN, "`{op}` took {took:?}");
    }
}

#[test]
fn the_outer_window_wins() {
    let (out, took) = within("nested scopes", Duration::from_secs(1) + MARGIN, || {
        let _outer = Scope::start(Duration::from_secs(1));
        let _inner = Scope::start(Duration::from_secs(60));
        let a = K.make_box(1.0, 1.0, 1.0).unwrap();
        let b = K.make_box(2.0, 2.0, 2.0).unwrap();
        testing::inject_hang("union");
        K.union(&a, &b).map(|_| ())
    });
    assert_deadline_error("union", &out.expect_err("union must stop"), "1 s");
    assert!(took < Duration::from_secs(1) + MARGIN);
}

#[test]
fn a_spent_window_fails_the_next_operation_at_once_and_reports_the_hit_once() {
    let (out, _) = within("a spent window", Duration::from_secs(1) + MARGIN, || {
        let a = K.make_box(1.0, 1.0, 1.0).unwrap();
        let b = K
            .translate(&K.make_box(1.0, 1.0, 1.0).unwrap(), [0.5, 0.0, 0.0])
            .unwrap();
        let scope = Scope::start(Duration::from_secs(1));
        testing::inject_hang("union");
        let first = K.union(&a, &b).map(|_| ());
        let t = Instant::now();
        let second = K.difference(&a, &b).map(|_| ());
        let second_took = t.elapsed();
        let hit = deadline::take_hit();
        let again = deadline::take_hit();
        drop(scope);
        // No window: the same operation runs to its end.
        let after = K.union(&a, &b).map(|_| ());
        let after_hit = deadline::take_hit();
        (first, second, second_took, hit, again, after, after_hit)
    });
    let (first, second, second_took, hit, again, after, after_hit) = out;
    assert_deadline_error("union", &first.expect_err("union must stop"), "1 s");
    let second = second.expect_err("the window is spent");
    assert!(second.is_deadline(), "{second}");
    assert!(second.message.contains("`difference`"), "{second}");
    assert!(second_took < Duration::from_millis(500), "{second_took:?}");
    let hit = hit.expect("the hit is recorded");
    assert!(hit.message.contains("`union`"), "first hit: {hit}");
    assert!(again.is_none(), "a hit is returned once");
    after.expect("without a window the union runs");
    assert!(after_hit.is_none());
}

#[test]
fn a_fast_operation_under_a_window_is_unchanged() {
    let (out, _) = within("a fast union", Duration::from_secs(30), || {
        let _scope = Scope::start(Duration::from_secs(10));
        let a = K.make_box(2.0, 2.0, 2.0).unwrap();
        let b = K
            .translate(&K.make_box(2.0, 2.0, 2.0).unwrap(), [1.0, 0.0, 0.0])
            .unwrap();
        let u = K.union(&a, &b).unwrap();
        (K.volume(&u).unwrap(), deadline::take_hit())
    });
    // Analytic: two 2×2×2 boxes overlapping by 1×2×2: 8 + 8 − 4 = 12.
    assert!((out.0 - 12.0).abs() < 1e-9, "{}", out.0);
    assert!(out.1.is_none());
}
