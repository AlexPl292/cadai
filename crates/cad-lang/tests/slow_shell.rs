//! T113 acceptance checks: the shell of a rounded, drafted, sphere-topped cover (the T111
//! way out, with R8 and R5 corner rounds) returns in time, with its volume and area.
//!
//! Provenance:
//! - R8 volume: oracle `tests/oracle/shell_round_ends.py` (build123d `offset`, OCP 8.0.1, on
//!   cadai's STEP of the part before the shell), measure.py 33124.64796989072. Tolerance
//!   1e-4 relative, as in `shell_round_ends.rs` (reason in T111 Research).
//! - Time: the T113 criterion is 10 s for eval and the result's metrics, as `cad eval` prints
//!   them. The time goes to the area and volume integrals, so the checks count their
//!   Gauss-Kronrod rules: a count does not depend on the machine's load (T210). Limits
//!   `R8_RULES` and `R5_RULES`: measured 186103 and 304762 (2.6 s and 2.5 s in T113); without
//!   the absolute floors and the constant-v edge skip of T113, 3992106 and 5059712 (10.6 s
//!   and 72 s); R5 without the floors 1073936, without the edge skip 1682018.
//! - Area convergence: no expected value. The area at the default work budget must not
//!   change when the budget is 10 times larger; a face that spends its budget on an
//!   integrand that is only noise leaves its real edges at a coarse estimate.

use std::sync::mpsc;
use std::thread;

use cad_kernel::testing::{integration_rules, set_limits_lifted, HANG_GUARD};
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

const R8_RULES: u64 = 300_000;
const R5_RULES: u64 = 500_000;

fn cover(r: u32) -> String {
    format!(
        "{PART}c = base.fillet(base.edges(type=\"other\"), {r})\n\
         r6 = c.fillet(c.edges(min_z=4, min_length=12, max_y=-1) - c.edges(created_by=c), 5)\n\
         part = r6.shell(r6.faces(\"<Z\") + r6.faces(\">Y\"), 3)\n"
    )
}

/// Integration work of an eval with the metrics of its result.
struct Work {
    /// Gauss-Kronrod rules of eval and metrics together.
    total: u64,
    /// Rules of the volume of the result alone.
    volume: u64,
}

/// Eval and metrics of `src` on their own thread, with their work. Fails when they need more
/// than `limit` rules, or when the volume does not come from the counted integrator.
fn within(src: String, limit: u64, what: &str) -> Metrics {
    let (tx, rx) = mpsc::channel();
    thread::spawn(move || {
        // The self-intersection check budget keeps the shell in time: keep it under the
        // gate's switch.
        set_limits_lifted(Some(false));
        let out = eval(&OcctKernel, &src)
            .map_err(|e| e.to_string())
            .and_then(|model| {
                let m = OcctKernel
                    .metrics(model.result())
                    .map_err(|e| e.to_string())?;
                let total = integration_rules();
                // A copy has no cached volume.
                let copy = OcctKernel
                    .translate(model.result(), [0.0; 3])
                    .map_err(|e| e.to_string())?;
                let before = integration_rules();
                OcctKernel.volume(&copy).map_err(|e| e.to_string())?;
                let volume = integration_rules() - before;
                Ok((m, Work { total, volume }))
            });
        let _ = tx.send(out);
    });
    let (m, work) = rx
        .recv_timeout(HANG_GUARD)
        .unwrap_or_else(|_| panic!("{what} did not return"))
        .unwrap_or_else(|e| panic!("{what} must shell: {e}"));
    assert!(
        work.total <= limit,
        "{what} took {} integration rules, limit {limit}",
        work.total
    );
    // At least one rule per face. OCCT's own volume integral, which is not counted, spends
    // seconds on the noise of these offset faces.
    assert!(
        work.volume >= m.faces as u64,
        "the volume of {what} took {} rules for {} faces: not the counted integrator",
        work.volume,
        m.faces
    );
    m
}

#[test]
fn cover_with_r8_corners_shells_in_time_like_the_oracle() {
    let m = within(cover(8), R8_RULES, "the R8 cover");
    assert!(m.valid, "the R8 shell is invalid");
    assert_eq!(m.solids, 1);
    let rel = (m.volume - ORACLE_R8_VOLUME).abs() / ORACLE_R8_VOLUME;
    assert!(
        rel <= 1e-4,
        "volume {} expected {ORACLE_R8_VOLUME} (relative error {rel:e}, allowed 1e-4)",
        m.volume
    );
}

/// The R5 cover is the slowest one.
#[test]
fn cover_with_r5_corners_returns_in_time() {
    let m = within(cover(5), R5_RULES, "the R5 cover");
    assert!(m.valid, "the R5 shell is invalid");
    assert_eq!(m.solids, 1);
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
