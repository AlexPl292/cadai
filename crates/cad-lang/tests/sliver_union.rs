//! T256 acceptance checks: a union of two nearly coaxial cylinders (an arm arc 1.84e-5 off a
//! boss axis) gives no sliver face; a fuzzy retry that removes the sliver wins, with a
//! warning. A real small face is not a sliver and keeps the plain result.
//!
//! Provenance of expected values:
//! - Reproducer `body`: the exact construction (full-precision tangent points) has 11
//!   faces, the smallest 800 mm² (the arm's 20 × 40 end face at x = −40); build123d on
//!   cadai's STEP export of the exact program. A face below 1 mm² is the sliver.
//! - Reproducer `result` volume 264328.94: build123d `fillet(4, all edges)` on cadai's STEP
//!   export of the program with full-precision tangent points (circle formulas: R50 centre
//!   (10, 40), R200 centre (109.153851, −72.554493), boss centre (80, 100), R35 centre
//!   (75, 40.208696)) gives 264328.9381; build123d `fuse(tol=2e-5)` of cadai's STEP exports
//!   of the 5-decimal `arm` and `boss`, then the same fillet, gives 264328.5366.
//! - Stepped boxes: two boxes 10³ that share a 9.99 × 10 patch of a face: volume 2000
//!   (analytic); faces: 5 + 5 per box minus the shared patch side = 10, with two step faces
//!   0.01 × 10 = 0.1 mm² at z = 10 (analytic).
//! - Positions: a binary operation at its operator; columns counted with
//!   `awk '{print index($0, "+")}'`.

use cad_kernel::{Kernel, OcctKernel, OcctShape};
use cad_lang::{eval, Model};

const ARM_BOSS: &str = "front = polyline([[-40, 0], [-40, 40], radius_arc([-23.05128, 77.51816], -50), radius_arc([75.83516, 124.65064], -200), radius_arc([77.91667, 75.08696], -25, large=true), radius_arc([40, 40.2087], 35), [40, 0]], plane=XZ)
arm = extrude(front, 20).move(0, -20, 0)
boss = cylinder(25, 50).rotate(90, axis=X).move(80, -20, 100)
body = arm + boss
";

const STEPPED: &str = "result = box(10, 10, 10) + box(10, 10, 10).move(0.01, 0, 10)";

fn ok(src: &str) -> Model<OcctShape> {
    match eval(&OcctKernel, src) {
        Ok(m) => m,
        Err(e) => panic!("expected success for {src:?}, got: {e}"),
    }
}

fn part<'a>(m: &'a Model<OcctShape>, name: &str) -> &'a OcctShape {
    &m.parts
        .iter()
        .find(|(n, _)| n == name)
        .unwrap_or_else(|| panic!("no part {name}"))
        .1
}

#[test]
fn union_of_nearly_coaxial_cylinders_has_no_sliver_face() {
    let m = ok(&format!("{ARM_BOSS}result = body\n"));
    let body = part(&m, "body");
    let faces = OcctKernel.faces(body).unwrap();
    let smallest = faces.iter().map(|f| f.size).fold(f64::INFINITY, f64::min);
    assert!(
        smallest >= 1.0,
        "smallest face area {smallest} (a sliver); faces: {}",
        faces.len()
    );
    assert!(OcctKernel.is_valid(body).unwrap());
}

#[test]
fn union_names_the_fuzzy_fallback() {
    let m = ok(&format!("{ARM_BOSS}result = body\n"));
    // The union's STEP export fails its round trip (at T256's commit too), so T277's
    // nearly-coaxial warning is there as well; this check counts the retry warnings.
    let retries: Vec<_> = m
        .warnings
        .iter()
        .filter(|w| w.message.contains("needed a retry"))
        .collect();
    assert_eq!(retries.len(), 1, "warnings: {:?}", m.warnings);
    let w = retries[0];
    assert_eq!((w.line, w.col), (4, 12), "wrong position: {w}");
    assert!(!w.hint.trim().is_empty(), "warning without a hint: {w}");
    let text = w.to_string();
    for word in ["needed a retry", "fuzzy value"] {
        assert!(text.contains(word), "{text:?} does not mention {word:?}");
    }
}

#[test]
fn fillet_after_the_union_works() {
    let m = ok(&format!("{ARM_BOSS}result = body.edges().fillet(4)\n"));
    let r = part(&m, "result");
    let mt = OcctKernel.metrics(r).unwrap();
    assert!(mt.valid, "result is invalid");
    assert_eq!(mt.solids, 1);
    let want = 264328.94;
    assert!(
        (mt.volume - want).abs() <= 1e-4 * want,
        "volume {}, expected {want} within 1e-4",
        mt.volume
    );
}

#[test]
fn real_small_step_faces_stay() {
    let m = ok(STEPPED);
    assert!(m.warnings.is_empty(), "warnings: {:?}", m.warnings);
    let r = part(&m, "result");
    let mt = OcctKernel.metrics(r).unwrap();
    assert_eq!(mt.faces, 10);
    assert!(
        (mt.volume - 2000.0).abs() <= 1e-6 * 2000.0,
        "volume {}",
        mt.volume
    );
    let steps: Vec<_> = OcctKernel
        .faces(r)
        .unwrap()
        .into_iter()
        .filter(|f| (f.size - 0.1).abs() < 1e-6 && (f.center[2] - 10.0).abs() < 1e-9)
        .collect();
    assert_eq!(steps.len(), 2, "step faces: {steps:?}");
}

/// Review check: a real step 0.001 wide on a 100 mm part (model size 142.8) is no sliver.
/// Two boxes 100 × 100 × 10 sharing a 99.999 × 100 patch: 12 faces (6 + 6, the shared
/// patch side splits each touching face into one step face 0.001 × 100 = 0.1 mm² at z = 10
/// that stays), volume 200000 (analytic); the plain union at 0ac6f9b gives exactly this.
#[test]
fn thin_real_step_on_a_large_part_stays() {
    let m = ok("result = box(100, 100, 10) + box(100, 100, 10).move(0.001, 0, 10)");
    assert!(m.warnings.is_empty(), "warnings: {:?}", m.warnings);
    let r = part(&m, "result");
    let steps = OcctKernel
        .faces(r)
        .unwrap()
        .into_iter()
        .filter(|f| (f.size - 0.1).abs() < 1e-6 && (f.center[2] - 10.0).abs() < 1e-9)
        .count();
    assert_eq!(steps, 2, "step faces");
}
