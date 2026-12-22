//! T067 acceptance check: surface area finishes on a fillet blend face whose area
//! integrand is noisy at the 1e-12 level, and stays precise there.
//!
//! Fixture `tests/data/blend_rib.step`: written by build123d 0.14.0 `export_step` from the
//! oracle script `oracle/tests/fixtures/blend_rib.py` (plate, boss, sloped rib with a
//! near-full round and fillets).
//!
//! Provenance of `BLEND_RIB_AREA`: the oracle env, `BRepGProp.SurfaceProperties_s` on the
//! imported fixture with eps 1e-9 / 1e-10 / 1e-11 gives 6543.43894959584 /
//! 6543.438949581821 / 6543.438949542685 (spread 8e-12 relative); the value is the eps 1e-10
//! one. OCCT's default fixed-order integration gives 6543.43962395217 (off by 1e-7).

use std::path::Path;
use std::sync::mpsc;
use std::thread;

use cad_kernel::testing::{integration_rules, HANG_GUARD};
use cad_kernel::{Kernel, Metrics, OcctKernel};

const BLEND_RIB_AREA: f64 = 6_543.438_949_581_821;

/// Gauss-Kronrod rules that the metrics of the fixture may use (T210). Measured: 30390;
/// 265280 when a noise-only integrand has no absolute floor and spends the work budget;
/// without the budget too, they do not finish (T067: minutes).
const METRICS_RULES: u64 = 100_000;

/// Runs `f` on its own thread; returns its value and the integration rules it used. The
/// rules are counted, not timed: a time depends on the machine's load (T210).
fn counted<T: Send + 'static>(what: &str, f: impl FnOnce() -> T + Send + 'static) -> (T, u64) {
    let (tx, rx) = mpsc::channel();
    thread::spawn(move || {
        let v = f();
        let _ = tx.send((v, integration_rules()));
    });
    match rx.recv_timeout(HANG_GUARD) {
        Ok(v) => v,
        Err(_) => panic!("{what} did not finish in {HANG_GUARD:?}"),
    }
}

/// Review check: when the work budget runs out, the area is still a finite best estimate
/// and the face does not keep splitting. Budget 0: every integral takes one Gauss-Kronrod
/// rule per piece; 1000: the budget runs out on the blend face. 200000 is the default: a
/// smaller budget must save rules.
#[test]
fn exhausted_budget_still_gives_an_estimate_in_time() {
    let mut used = Vec::new();
    for budget in [0_i64, 1000, 200_000] {
        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/blend_rib.step");
        let (area, rules) = counted("area with a small budget", move || {
            let k = OcctKernel;
            k.import_step(&path)
                .expect("import_step")
                .area_with_budget(budget)
                .expect("area_with_budget")
        });
        assert!(area.is_finite(), "budget {budget}: area {area}");
        let rel = (area - BLEND_RIB_AREA).abs() / BLEND_RIB_AREA;
        assert!(
            rel <= 1e-3,
            "budget {budget}: area {area} expected {BLEND_RIB_AREA} (relative error {rel:e}, allowed 1e-3)"
        );
        used.push(rules);
    }
    assert!(
        0 < used[0] && used[0] < used[1] && used[1] < used[2],
        "rules at the budgets 0, 1000 and 200000: {used:?}"
    );
}

#[test]
fn blend_rib_area_finishes_and_is_precise() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/blend_rib.step");
    let (m, rules): (Metrics, u64) = counted("metrics of blend_rib.step", move || {
        let k = OcctKernel;
        k.metrics(&k.import_step(&path).expect("import_step"))
            .expect("metrics")
    });
    assert!(
        (1..=METRICS_RULES).contains(&rules),
        "{rules} integration rules, limit {METRICS_RULES}"
    );
    assert!(m.valid);
    assert_eq!(m.solids, 1);
    let rel = (m.area - BLEND_RIB_AREA).abs() / BLEND_RIB_AREA;
    assert!(
        rel <= 1e-6,
        "area {} expected {BLEND_RIB_AREA} (relative error {rel:e}, allowed 1e-6)",
        m.area
    );
}
