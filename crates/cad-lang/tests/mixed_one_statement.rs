//! T202 acceptance checks: a fillet or chamfer whose selection runs from concave into convex
//! edges, which one OCCT call cannot make, succeeds in one statement when the two steps
//! (the concave edges first, then the same convex edges on that result) work.
//!
//! Provenance:
//! - `YOKE` fillet R2: build123d, the same two stages (oracle/measure.py, Gauss-Kronrod:
//!   40991.25609273811; build123d `.volume` 40991.26419830257 agrees to 2e-7). The T086
//!   checks (`mixed_convexity_loop.rs`) carry the same value.
//! - `JOINT` chamfer 2: build123d, the body and the two chamfer stages
//!   (`tests/oracle/joint_chamfer_two_steps.py`, oracle/measure.py): 197221.27445504142,
//!   valid, 1 solid. On cadai's STEP export of `body` the same stages give
//!   197221.27488090217 (2e-9 relative).
//! - The box: a cube of side a with every edge rounded r is the Minkowski sum of a cube of
//!   side a − 2r and a ball r: (a−2r)³ + 6(a−2r)²r + 3π(a−2r)r² + 4/3 πr³.

use std::f64::consts::PI;
use std::sync::mpsc;
use std::time::Duration;

use cad_kernel::deadline::Scope;
use cad_kernel::{Kernel, Metrics, OcctKernel};
use cad_lang::eval;

const YOKE: &str = "u = extrude(rect(48, 40, center=true, plane=XZ).move(0, 0, 20) + circle(24, at=[0, 40], plane=XZ), 22, symmetric=true)\n\
    hub = u + cylinder(13, 27).move(0, 0, 40)\n\
    cut = hub - extrude(rect(22, 41, center=true, plane=XZ).move(0, 0, 19.5) + circle(11, at=[0, 40], plane=XZ), 40, symmetric=true)\n";

const YOKE_R2: f64 = 40991.25609273811;

const JOINT: &str = "sph = sphere(35).move(110, 50, 25) & box(80, 80, 50).move(70, 10, 0)\n\
                     slab = box(110, 40, 10).move(0, 10, 40)\n\
                     body = sph + slab\n\
                     sel = body.edges(min_x=70, min_z=1)\n";

const JOINT_C2: f64 = 197221.27445504142;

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
    match rx.recv_timeout(Duration::from_secs(120)) {
        Ok(Ok(m)) => m,
        Ok(Err(e)) => panic!("expected success for {src:?}, got: {e}"),
        Err(_) => panic!("{src:?} did not finish in 120 s"),
    }
}

fn assert_volume(src: &str, want: f64, rel: f64) {
    let m = metrics(src);
    assert!(m.valid, "valid: {src}");
    assert_eq!(m.solids, 1, "one solid: {src}");
    assert!(
        (m.volume - want).abs() <= rel * want,
        "volume {}, expected {want}: {src}",
        m.volume
    );
}

#[test]
fn mixed_loop_fillet_in_one_statement() {
    assert_volume(
        &format!("{YOKE}result = (cut.edges(created_by=hub) - cut.edges(\">Z\")).fillet(2)\n"),
        YOKE_R2,
        1e-6,
    );
}

#[test]
fn mixed_loop_fillet_with_the_convex_edges_first() {
    assert_volume(
        &format!(
            "{YOKE}convex = cut.edges(created_by=hub) & cut.edges(created_by=cut)\n\
             concave = cut.edges(created_by=hub) - cut.edges(\">Z\") - cut.edges(created_by=cut)\n\
             result = (convex + concave).fillet(2)\n"
        ),
        YOKE_R2,
        1e-6,
    );
}

#[test]
fn mixed_chamfer_in_one_statement() {
    assert_volume(&format!("{JOINT}result = sel.chamfer(2)\n"), JOINT_C2, 1e-6);
}

/// The faces of both steps carry the statement name.
#[test]
fn both_steps_are_created_by_the_statement() {
    let src = format!(
        "{YOKE}r = (cut.edges(created_by=hub) - cut.edges(\">Z\")).fillet(2)\n\
         result = r\n"
    );
    let model = eval(&OcctKernel, &src).unwrap_or_else(|e| panic!("{e}"));
    let faces = OcctKernel.faces(model.result()).expect("faces");
    let own = faces
        .iter()
        .filter(|f| f.tags.iter().any(|t| t == "r"))
        .count();
    // One round face per sharp selected edge: 9 edges (7 concave, 2 convex).
    assert!(own >= 9, "{own} faces tagged `r`");
}

/// A selection that one kernel call rounds gives the exact one-call result.
#[test]
fn one_call_fillet_is_unchanged() {
    let (a, r): (f64, f64) = (10.0, 1.0);
    let c = a - 2.0 * r;
    let want = c.powi(3) + 6.0 * c * c * r + 3.0 * PI * c * r * r + 4.0 / 3.0 * PI * r.powi(3);
    assert_volume(
        "b = box(10, 10, 10)\nresult = b.edges().fillet(1)\n",
        want,
        1e-9,
    );
}

/// CPU time used by this thread. Wall time would depend on the machine's load: a kernel call
/// that waits for a CPU checks the window late.
fn thread_cpu_time() -> Duration {
    let mut t = libc::timespec {
        tv_sec: 0,
        tv_nsec: 0,
    };
    // SAFETY: `t` is a valid timespec; the clock id is supported on macOS and Linux.
    let rc = unsafe { libc::clock_gettime(libc::CLOCK_THREAD_CPUTIME_ID, &mut t) };
    assert_eq!(rc, 0, "clock_gettime");
    Duration::new(t.tv_sec as u64, t.tv_nsec as u32)
}

/// The two steps run under the kernel time window: a short window stops the eval in time
/// (the work after the window ends stays small).
#[test]
fn two_steps_stay_in_the_time_window() {
    for ms in [300, 900, 1500] {
        let limit = Duration::from_millis(ms);
        let src =
            format!("{YOKE}result = (cut.edges(created_by=hub) - cut.edges(\">Z\")).fillet(2)\n");
        let (tx, rx) = mpsc::channel();
        std::thread::spawn(move || {
            let _scope = Scope::start(limit);
            let start = thread_cpu_time();
            let out = eval(&OcctKernel, &src).map(|_| ());
            let _ = tx.send((out, thread_cpu_time() - start));
        });
        // A guard against a hang, not the bound under test.
        let (_, took) = rx
            .recv_timeout(Duration::from_secs(120))
            .unwrap_or_else(|_| panic!("{ms} ms window: the eval did not return"));
        assert!(
            took < limit + Duration::from_secs(3),
            "{ms} ms window: took {took:?}"
        );
    }
}
