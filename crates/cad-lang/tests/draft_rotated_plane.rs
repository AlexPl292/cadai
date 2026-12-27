//! T289 acceptance checks: a draft of the side walls of a rounded plate joined to a tube
//! that crosses it (reproducer D, ModelMania 2024 phase 2) gives a valid solid instead of
//! looping in OCCT.
//!
//! OCCT 7.9.3 loops on the tube's end plane, whose normal is off +Y by rounding noise
//! (1e-16, from the rotation). Unbounded, it ends after minutes with the right solid, so the
//! check with lifted limits holds the values and the checks with held limits (the draft's
//! own limit of 8 s, 25 times the time the draft takes in release) show the loop.
//!
//! Provenance of the expected values:
//! - Volume 17119.916828182962: build123d's OCCT (OCP 8.0.1 in `oracle/.venv`),
//!   `BRepOffsetAPI_DraftAngle` on the STEP export of `pt` (`cad export`), pull +Z, 5°,
//!   neutral plane z = 0, the 5 wall faces; `BRepCheck_Analyzer` valid, volume from
//!   `BRepGProp.VolumeProperties` (measured in the T289 plan). The same volume with only one
//!   side plane added: OCP's `Add` pulls in its tangent chain.
//! - Bbox (analytic): the drafted walls lean out by depth · tan 5° below the neutral plane
//!   z = 0, so the end wall at the plate bottom z = −5 reaches x = −5 · tan 5° and the side
//!   walls at the tube bottom z = −20 reach y = −20 · tan 5° and 30 + 20 · tan 5°. The
//!   wall x = 60 is not drafted; the top is z = 0 and the tube bottom z = −20.

use std::sync::mpsc;

use cad_kernel::testing::HANG_GUARD;
use cad_kernel::{Kernel, Metrics, OcctKernel};
use cad_lang::eval;

const PT: &str = "plate = extrude(rect(60, 30, at=[30, 15], plane=XY.offset(-5)), 5).edges(\"|Z\", max_x=1).fillet(8)\n\
                  tube = cylinder(10, 30).rotate(-90, axis=X).move(20, 0, -10)\n\
                  pt = plate + tube\n";

const D_WALLS: &str =
    "walls = pt.faces(\"#Z\", max_x=59) + pt.faces(type=\"cylinder\", created_by=plate)\n\
                       result = walls.draft(5, XY)\n";

const D_ONE_SIDE: &str = "result = pt.faces(\"#Z\", max_x=59, max_y=1).draft(5, XY)\n";

const WANT_VOLUME: f64 = 17119.916828182962;

/// Metrics of `result` and the number of draft builds of the eval, or the error text. Runs
/// in a thread with `lifted` time limits, behind a guard against a hang.
fn run(src: String, lifted: bool) -> Result<(Metrics, u64), String> {
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        cad_kernel::testing::set_limits_lifted(Some(lifted));
        let before = cad_kernel::testing::draft_builds();
        let out = match eval(&OcctKernel, &src) {
            Ok(m) => OcctKernel
                .metrics(m.result())
                .map(|metrics| (metrics, cad_kernel::testing::draft_builds() - before))
                .map_err(|e| format!("metrics failed: {e}")),
            Err(e) => Err(format!("{} Hint: {}", e.message, e.hint)),
        };
        let _ = tx.send(out);
    });
    match rx.recv_timeout(HANG_GUARD) {
        Ok(out) => out,
        Err(_) => panic!("the draft did not return in {HANG_GUARD:?}"),
    }
}

fn assert_drafted(m: &Metrics) {
    assert!(m.valid, "valid result");
    assert_eq!(m.solids, 1, "one solid");
    let rel = (m.volume - WANT_VOLUME).abs() / WANT_VOLUME;
    assert!(
        rel < 1e-6,
        "volume: got {}, want {WANT_VOLUME} (rel {rel:e})",
        m.volume
    );
}

#[test]
fn d_drafts_with_lifted_limits() {
    let m = match run(format!("{PT}{D_WALLS}"), true) {
        Ok((m, _)) => m,
        Err(e) => panic!("the draft of D failed: {e}"),
    };
    assert_drafted(&m);
    let t = 5f64.to_radians().tan();
    let want_min = [-5.0 * t, -20.0 * t, -20.0];
    let want_max = [60.0, 30.0 + 20.0 * t, 0.0];
    for i in 0..3 {
        assert!(
            (m.bbox.min[i] - want_min[i]).abs() < 1e-3,
            "bbox min[{i}]: got {}, want {}",
            m.bbox.min[i],
            want_min[i]
        );
        assert!(
            (m.bbox.max[i] - want_max[i]).abs() < 1e-3,
            "bbox max[{i}]: got {}, want {}",
            m.bbox.max[i],
            want_max[i]
        );
    }
}

/// Held limits: unbounded, OCCT 7.9.3 ends this draft after minutes, past the draft's own
/// limit.
#[test]
fn d_with_one_side_plane_drafts_its_chain() {
    let (m, builds) = match run(format!("{PT}{D_ONE_SIDE}"), false) {
        Ok(out) => out,
        Err(e) => panic!("the draft of one side plane failed: {e}"),
    };
    assert_drafted(&m);
    assert_eq!(builds, 1, "the draft builds once");
}

#[test]
fn d_with_held_limits_builds_once() {
    let (m, builds) = match run(format!("{PT}{D_WALLS}"), false) {
        Ok(out) => out,
        Err(e) => panic!("the draft of D failed: {e}"),
    };
    assert_drafted(&m);
    assert_eq!(builds, 1, "the draft builds once");
}
