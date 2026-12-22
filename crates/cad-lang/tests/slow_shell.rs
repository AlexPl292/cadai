//! T113 acceptance checks: the shell of a rounded, drafted, sphere-topped cover (the T111
//! way out, with R8 and R5 corner rounds) returns in time, with its volume and area.
//!
//! Provenance:
//! - R8 volume: oracle `tests/oracle/shell_round_ends.py` (build123d `offset`, OCP 8.0.1, on
//!   cadai's STEP of the part before the shell), measure.py 33124.64796989072. Tolerance
//!   1e-4 relative, as in `shell_round_ends.rs` (reason in T111 Research).
//! - Time limit 10 s: task criterion (eval and the result's metrics, as `cad eval` prints
//!   them).
//! - Area convergence: no expected value. The area at the default work budget must not
//!   change when the budget is 10 times larger; a face that spends its budget on an
//!   integrand that is only noise leaves its real edges at a coarse estimate.

use std::sync::mpsc;
use std::thread;
use std::time::Duration;

use cad_kernel::{Kernel, Metrics, OcctKernel};
use cad_lang::eval;

const PART: &str = "plan = rect(100, 80).move(-50, -80, 0) & circle(60, at=[0, -20])\n\
     inner = rect(56, 60).move(-28, -60, 0) & circle(40, at=[0, -20])\n\
     b0 = extrude(plan, 60)\n\
     b1 = b0.draft(b0.faces() - b0.faces(\"+Z\") - b0.faces(\"-Z\") - b0.faces(\">Y\"), 12, XY)\n\
     band = b1 & sphere(130).move(0, 0, -95)\n\
     p0 = extrude(inner, 60)\n\
     p1 = p0.draft(p0.faces() - p0.faces(\"+Z\") - p0.faces(\"-Z\") - p0.faces(\">Y\"), 12, XY)\n\
     plateau = p1 & sphere(140).move(0, 0, -95)\n\
     base = band + plateau\n";

const ORACLE_R8_VOLUME: f64 = 33_124.647_969_890_72;

fn cover(r: u32) -> String {
    format!(
        "{PART}c = base.fillet(base.edges(type=\"other\"), {r})\n\
         r6 = c.fillet(c.edges(min_z=4, min_length=12, max_y=-1) - c.edges(created_by=c), 5)\n\
         part = r6.shell(r6.faces(\"<Z\") + r6.faces(\">Y\"), 3)\n"
    )
}

/// Eval and metrics of `src` on their own thread; `None` if they do not finish in 10 s.
fn eval_in_time(src: String) -> Option<Result<Metrics, String>> {
    let (tx, rx) = mpsc::channel();
    thread::spawn(move || {
        // The self-intersection check budget keeps the shell in time: keep it under the
        // gate's switch.
        cad_kernel::testing::set_limits_lifted(Some(false));
        let out = eval(&OcctKernel, &src)
            .map_err(|e| e.to_string())
            .and_then(|m| OcctKernel.metrics(m.result()).map_err(|e| e.to_string()));
        let _ = tx.send(out);
    });
    rx.recv_timeout(Duration::from_secs(10)).ok()
}

#[test]
fn cover_with_r8_corners_shells_in_time_like_the_oracle() {
    let m = eval_in_time(cover(8))
        .expect("the R8 cover did not shell in 10 s")
        .unwrap_or_else(|e| panic!("the R8 cover must shell: {e}"));
    assert!(m.valid, "the R8 shell is invalid");
    assert_eq!(m.solids, 1);
    let rel = (m.volume - ORACLE_R8_VOLUME).abs() / ORACLE_R8_VOLUME;
    assert!(
        rel <= 1e-4,
        "volume {} expected {ORACLE_R8_VOLUME} (relative error {rel:e}, allowed 1e-4)",
        m.volume
    );
}

#[test]
fn cover_with_r5_corners_returns_in_time() {
    match eval_in_time(cover(5)).expect("the R5 cover did not return in 10 s") {
        Ok(m) => {
            assert!(m.valid, "the R5 shell is invalid");
            assert_eq!(m.solids, 1);
        }
        Err(e) => assert!(
            e.contains("in time"),
            "an R5 error must say that the shell did not finish in time: {e}"
        ),
    }
}

/// Review check: the gate runs tests in parallel, so a 10 s limit needs headroom. The R5
/// cover (the slowest) must finish in half of it.
#[test]
fn cover_with_r5_corners_returns_with_headroom() {
    let (tx, rx) = mpsc::channel();
    thread::spawn(move || {
        cad_kernel::testing::set_limits_lifted(Some(false));
        let out = eval(&OcctKernel, &cover(5))
            .map_err(|e| e.to_string())
            .and_then(|m| OcctKernel.metrics(m.result()).map_err(|e| e.to_string()));
        let _ = tx.send(out);
    });
    let out = rx
        .recv_timeout(Duration::from_secs(5))
        .expect("the R5 cover did not return in 5 s");
    let m = out.unwrap_or_else(|e| panic!("the R5 cover shells: {e}"));
    assert!(m.valid && m.solids == 1);
}

#[test]
fn cover_area_does_not_change_with_a_larger_budget() {
    // R5: its offset faces have edges along which v does not change (T113 Research).
    let model = eval(&OcctKernel, &cover(5)).expect("the R5 cover shells");
    let area = OcctKernel.metrics(model.result()).expect("metrics").area;
    let larger = model
        .result()
        .area_with_budget(2_000_000)
        .expect("area_with_budget");
    let rel = (area - larger).abs() / larger;
    assert!(
        rel <= 1e-10,
        "area {area} at the default budget, {larger} at 10× (relative difference {rel:e}, \
         allowed 1e-10)"
    );
}
