//! T127 acceptance checks: a closed rim fillet that fails at a shallow convex kink of the
//! part names the kink and the way out.
//!
//! Reproducer: an arch profile on XZ, mirror-symmetric in x. A tapered line from
//! (±xb, 0) to (±24, 40), with xb = 24 − 40·tan(a), meets the arc through (24, 40),
//! (0, 64), (−24, 40). That arc has its centre at (0, 40) and radius 24, so its tangent at
//! (±24, 40) is vertical, and the kink between the tapered face and the arc face is the
//! taper angle a (analytic). Side pockets cut the rims; each rim crosses the kink line at
//! (±24, ±6, 40). OCCT rounds the rims at a = 0° and 25° and fails at a = 7° (T125).
//!
//! Volume provenance (way out, kink rounded in the profile with `fillet2d(5)`): oracle OCP
//! 8.0.1 on cadai's STEP export of `p` for that profile, build123d `fillet` of the 16 rim
//! edges, `BRepGProp::VolumeProperties` eps 1e-9, largest tolerance 1e-4:
//! 49415.62642962391. The oracle's two mirror sides differ by 7.8e-6 relative, so the
//! tolerance is 1e-4.
//!
//! The 7° failure is a stock OCCT defect. The patched build (`CADAI_OCCT=local`, T134) rounds
//! that rim (`rim_arc_end_fillet.rs`), so the error checks run only on stock OCCT.

use cad_kernel::{occt, Kernel, OcctKernel};
use cad_lang::eval;

/// True on a patched build whose queue has patch 0002 (only 7.9.3), where the 7° rim rounds
/// and no kink error is expected.
fn kink_fixed_in_occt() -> bool {
    let info = occt::info();
    let patched = info.patched && info.version == "7.9.3";
    if patched {
        eprintln!("skipped: the patched OCCT rounds the 7° rim (T134)");
    }
    patched
}

fn model(taper: &str, rounded: bool) -> String {
    let profile =
        "polyline([[-xb, 0], [xb, 0], [24, 40], arc([0, 64], [-24, 40]), [-xb, 0]], plane=XZ)";
    let outer = if rounded {
        format!("{profile}.fillet2d(5, at=[[24, 40], [-24, 40]])")
    } else {
        profile.to_string()
    };
    format!(
        "xb = 24 - 40 * tan({taper})\n\
         outer = {outer}\n\
         body = extrude(outer, 20, symmetric=true)\n\
         pocket = extrude(rect(80, 60, center=true, plane=XZ).move(0, 0, 40) - rect(36, 80, center=true, plane=XZ).move(0, 0, 40), 12, symmetric=true) & box(80, 12, 25).move(-40, -6, 20)\n\
         p = body - pocket\n\
         rim = p.edges(created_by=pocket) & p.edges(convex=true)\n\
         result = rim.fillet(2)\n"
    )
}

fn valid_volume(src: &str) -> f64 {
    let m = eval(&OcctKernel, src).unwrap_or_else(|e| panic!("expected success: {e}"));
    assert!(OcctKernel.is_valid(m.result()).expect("validity"), "valid");
    OcctKernel.volume(m.result()).expect("volume")
}

#[test]
fn rim_across_a_7_degree_kink_names_the_kink_and_the_way_out() {
    if kink_fixed_in_occt() {
        return;
    }
    let e = match eval(&OcctKernel, &model("7", false)) {
        Ok(_) => panic!("expected an error"),
        Err(e) => e,
    };
    // The method name of `rim.fillet(2)` on line 7.
    assert_eq!((e.line, e.col), (7, 14), "{e}");
    let msg = &e.message;
    assert!(msg.contains("7°"), "kink angle: {e}");
    assert!(
        msg.contains("(-24, 6, 40)") || msg.contains("(-24, -6, 40)"),
        "kink point: {e}"
    );
    assert!(msg.contains("cannot meet"), "cause: {e}");
    let hint = &e.hint;
    assert!(hint.contains("fillet2d("), "profile way out: {e}");
    assert!(
        hint.contains("[-24, 40]"),
        "corner in plane coordinates: {e}"
    );
    assert!(
        hint.contains("before"),
        "fillet the kink edge before the pocket: {e}"
    );
    let lower = hint.to_lowercase();
    assert!(!lower.contains("smaller"), "no smaller-radius advice: {e}");
    assert!(!lower.contains("leave"), "no leave-out advice: {e}");
}

/// Review check: the +x rim rounds alone (T125: `(rim & p.edges(min_x=0)).fillet(2)`
/// works), so its kinks at (24, ±6, 40) are no cause and the error does not name them.
#[test]
fn kinks_of_a_rim_that_rounds_alone_are_not_named() {
    if kink_fixed_in_occt() {
        return;
    }
    let e = match eval(&OcctKernel, &model("7", false)) {
        Ok(_) => panic!("expected an error"),
        Err(e) => e,
    };
    assert!(
        !e.message.contains("(24, 6, 40)") && !e.message.contains("(24, -6, 40)"),
        "kinks of the +x rim: {e}"
    );
    assert!(!e.hint.contains("[24, 40]"), "corner of the +x rim: {e}");
}

#[test]
fn kink_rounded_in_the_profile_gives_the_oracle_volume() {
    let v = valid_volume(&model("7", true));
    let expected = 49415.62642962391;
    let rel = (v - expected).abs() / expected;
    assert!(rel <= 1e-4, "volume {v} vs oracle {expected}: {rel:e}");
}

#[test]
fn no_false_alarm_at_25_degrees_or_without_a_kink() {
    for taper in ["25", "0"] {
        valid_volume(&model(taper, false));
    }
}
