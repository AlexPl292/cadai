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
use std::time::Duration;

use cad_kernel::{Kernel, Metrics, OcctKernel};

const BLEND_RIB_AREA: f64 = 6_543.438_949_581_821;

/// Runs `f` on its own thread; fails the test if it does not finish in `secs` seconds.
fn within<T: Send + 'static>(secs: u64, what: &str, f: impl FnOnce() -> T + Send + 'static) -> T {
    let (tx, rx) = mpsc::channel();
    thread::spawn(move || {
        let _ = tx.send(f());
    });
    match rx.recv_timeout(Duration::from_secs(secs)) {
        Ok(v) => v,
        Err(_) => panic!("{what} did not finish in {secs} s"),
    }
}

/// Review check: when the work budget runs out, the area is still a finite best estimate
/// and the face does not keep splitting. Budget 0: every integral takes one Gauss-Kronrod
/// rule per piece; 1000: the budget runs out on the blend face.
#[test]
fn exhausted_budget_still_gives_an_estimate_in_time() {
    for budget in [0_i64, 1000] {
        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/blend_rib.step");
        let area = within(10, "area with a small budget", move || {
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
    }
}

#[test]
fn blend_rib_area_finishes_and_is_precise() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/blend_rib.step");
    let m: Metrics = within(10, "metrics of blend_rib.step", move || {
        let k = OcctKernel;
        k.metrics(&k.import_step(&path).expect("import_step"))
            .expect("metrics")
    });
    assert!(m.valid);
    assert_eq!(m.solids, 1);
    let rel = (m.area - BLEND_RIB_AREA).abs() / BLEND_RIB_AREA;
    assert!(
        rel <= 1e-6,
        "area {} expected {BLEND_RIB_AREA} (relative error {rel:e}, allowed 1e-6)",
        m.area
    );
}
