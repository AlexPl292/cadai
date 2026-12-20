//! T176 acceptance checks: `rib(part, points, thickness, plane, draft)`.
//!
//! Provenance of expected values: analytic.
//! - Gusset: L-part = plate 60·20·5 = 6000 + wall 5·20·55 = 5500 (11500). The path [5, 45] →
//!   [45, 5] on XZ cuts off the right triangle (5, 5), (5, 45), (45, 5): area 40·40/2 = 800,
//!   rib 4 thick → 3200; total 14700.
//! - Drafted gusset: the triangle has hypotenuse L = 40√2 (the path) and height h = 20√2 (path to
//!   the corner). At distance d from the path the slice is L·(1 − d/h) long and 4 + 2·d·tan a
//!   wide: ∫₀ʰ L(1 − d/h)(4 + 2d·tan a) dd = L·h·(2 + tan a·h/3).
//! - Plate rib: plate 100·20·5 = 10000; the region between z = 25 and the plate top z = 5 is
//!   100·20, rib 6 thick → 12000; total 22000. Drafted: width 6 + 2·d·tan a for d = 0..20:
//!   100·∫₀²⁰ (6 + 2d·tan a) dd = 100·(120 + 400·tan a). The top (d = 0) stays 6 wide.
//! - Arc rib: the arc through [0, 25], [50, 35], [100, 25] has chord c = 100 and sagitta
//!   s = 10, so R = (c²/4 + s²)/(2s) = 130 and the angle θ = 2·asin(50/130); the region is the
//!   rectangle 100·20 plus the circular segment R²/2·(θ − sin θ).

use cad_core::select::Selection;
use cad_kernel::{Kernel, Metrics, OcctKernel, OcctShape};
use cad_lang::{eval, LangError, Model};

const GUSSET: &str = "part = box(60, 20, 5).move(0, -10, 0) + box(5, 20, 55).move(0, -10, 5)\n";
const PLATE: &str = "part = box(100, 20, 5).move(0, -10, 0)\n";

fn ok(src: &str) -> Model<OcctShape> {
    match eval(&OcctKernel, src) {
        Ok(m) => m,
        Err(e) => panic!("expected success for {src:?}, got: {e}"),
    }
}

fn metrics(src: &str) -> Metrics {
    let m = OcctKernel.metrics(ok(src).result()).unwrap();
    assert!(m.valid, "invalid result for {src:?}");
    assert_eq!(m.solids, 1, "not one solid for {src:?}");
    m
}

fn err(src: &str) -> LangError {
    match eval(&OcctKernel, src) {
        Ok(_) => panic!("expected an error for {src:?}"),
        Err(e) => {
            assert!(!e.hint.trim().is_empty(), "error without a hint: {e}");
            e
        }
    }
}

fn assert_close(got: f64, want: f64) {
    assert!(
        (got - want).abs() <= 1e-6 * want.abs().max(1.0),
        "got {got}, expected {want}"
    );
}

fn sel(src: &str) -> Selection {
    ok(src)
        .selection("sel")
        .unwrap_or_else(|| panic!("no selection `sel` in {src:?}"))
        .clone()
}

fn tan_deg(a: f64) -> f64 {
    a.to_radians().tan()
}

#[test]
fn plain_gusset_fills_the_triangle() {
    let m = metrics(&format!(
        "{GUSSET}result = rib(part, [[5, 45], [45, 5]], 4, plane=XZ)\n"
    ));
    assert_close(m.volume, 14700.0);
}

#[test]
fn drafted_gusset_widens_toward_the_part() {
    let m = metrics(&format!(
        "{GUSSET}result = rib(part, [[5, 45], [45, 5]], 4, plane=XZ, draft=4)\n"
    ));
    let (l, h) = (40.0 * 2f64.sqrt(), 20.0 * 2f64.sqrt());
    let want = 11500.0 + l * h * (2.0 + tan_deg(4.0) * h / 3.0);
    assert_close(want, 15754.842088789605);
    assert_close(m.volume, want);
}

#[test]
fn plain_plate_rib_volume_and_bbox() {
    let m = metrics(&format!(
        "{PLATE}result = rib(part, [[0, 25], [100, 25]], 6, plane=XZ)\n"
    ));
    assert_close(m.volume, 22000.0);
    assert_close(m.bbox.min[2], 0.0);
    assert_close(m.bbox.max[2], 25.0);
    assert_close(m.bbox.min[1], -10.0);
    assert_close(m.bbox.max[1], 10.0);
}

#[test]
fn drafted_plate_rib_keeps_a_6_wide_top() {
    let src = format!("{PLATE}r = rib(part, [[0, 25], [100, 25]], 6, plane=XZ, draft=4)\n");
    let m = metrics(&src);
    let want = 10000.0 + 100.0 * (120.0 + 400.0 * tan_deg(4.0));
    assert_close(want, 24797.072477740418);
    assert_close(m.volume, want);
    let top = sel(&format!("{src}sel = r.faces(\">Z\")\n"));
    assert_eq!(top.items.len(), 1, "{:?}", top.items);
    assert_close(top.items[0].bbox.min[1], -3.0);
    assert_close(top.items[0].bbox.max[1], 3.0);
    assert_close(top.items[0].bbox.min[2], 25.0);
}

#[test]
fn plate_rib_under_an_arc() {
    let m = metrics(&format!(
        "{PLATE}result = rib(part, [[0, 25], arc([50, 35], [100, 25])], 6, plane=XZ)\n"
    ));
    let r: f64 = 130.0;
    let theta = 2.0 * (50.0 / r).asin();
    let want = 10000.0 + 6.0 * (2000.0 + r * r / 2.0 * (theta - theta.sin()));
    assert_close(want, 26031.819537555817);
    assert_close(m.volume, want);
}

#[test]
fn rib_faces_carry_the_statement_name() {
    let src = format!("{GUSSET}r = rib(part, [[5, 45], [45, 5]], 4, plane=XZ, draft=4)\n");
    let faces = sel(&format!("{src}sel = r.faces(created_by=r)\n"));
    assert!(!faces.items.is_empty());
    metrics(&format!(
        "{src}result = r.edges(created_by=r, concave=true).fillet(1)\n"
    ));
}

/// ModelMania 2009 style: a plate that steps down 30 over a 35 run; an S-shaped rib 15 above
/// it (lines joined by R20 tangent arcs), drafted 4°, growing straight down.
/// Arc of a bend by φ at corner P: tangent length t = R·tan(φ/2), the middle is
/// e = R/cos(φ/2) − R from P along the bisector of the turn.
const STEPPED: &str = "\
plate = extrude(polygon([[0, 32], [0, 40], [40, 40], [75, 10], [115, 10], [115, 2], [75, 2], [40, 32]], plane=XZ), 40, symmetric=true)
phi = atan2(30, 35)
t = 20 * tan(phi / 2)
e = 20 / cos(phi / 2) - 20
r = rib(plate, [[0, 55], [40 - t, 55], arc([40 - e * sin(phi / 2), 55 - e * cos(phi / 2)], [40 + t * cos(phi), 55 - t * sin(phi)]), [75 - t * cos(phi), 25 + t * sin(phi)], arc([75 + e * sin(phi / 2), 25 + e * cos(phi / 2)], [75 + t, 25]), [115, 25]], 6, plane=XZ, draft=4, direction=[0, -1])
";

#[test]
fn s_shaped_drafted_rib_on_a_stepped_plate() {
    metrics(&format!("{STEPPED}result = r\n"));
    metrics(&format!(
        "{STEPPED}result = r.edges(created_by=r, concave=true).fillet(2)\n"
    ));
}

#[test]
fn closed_path_is_an_error() {
    let e = err(&format!(
        "{PLATE}r = rib(part, [[0, 25], [100, 25], [50, 40], [0, 25]], 6, plane=XZ)\n"
    ));
    assert!(e.message.contains("closed"), "{e}");
    assert_eq!((e.line, e.col), (2, 15), "{e}");
}

#[test]
fn rib_in_the_air_is_an_error() {
    let e = err(&format!(
        "{PLATE}r = rib(part, [[200, 25], [300, 25]], 6, plane=XZ)\n"
    ));
    assert!(e.message.contains("meet"), "{e}");
    assert_eq!((e.line, e.col), (2, 5), "{e}");
}

#[test]
fn non_positive_thickness_is_an_error() {
    for t in ["0", "-2"] {
        let e = err(&format!(
            "{PLATE}r = rib(part, [[0, 25], [100, 25]], {t}, plane=XZ)\n"
        ));
        assert!(e.message.contains("thickness"), "{e}");
        assert_eq!((e.line, e.col), (2, 37), "{e}");
    }
}

#[test]
fn draft_out_of_range_is_an_error() {
    for d in ["45", "-1", "60"] {
        let e = err(&format!(
            "{PLATE}r = rib(part, [[0, 25], [100, 25]], 6, plane=XZ, draft={d})\n"
        ));
        assert!(e.message.contains("draft"), "{e}");
        assert_eq!((e.line, e.col), (2, 50), "{e}");
    }
}

#[test]
fn plane_that_misses_the_part_is_an_error() {
    let e = err(&format!(
        "{PLATE}r = rib(part, [[0, 25], [100, 25]], 6, plane=XZ.offset(50))\n"
    ));
    assert!(e.message.contains("plane"), "{e}");
    assert_eq!((e.line, e.col), (2, 40), "{e}");
}

/// Review check: an arc that bulges above its named points still grows down to the part.
/// The arc through [0, 25], [15, 50], [100, 25] has its centre at [50, 12] (equal distance to
/// the three points), R² = 2669; the chord z = 25 is 13 above the centre, so the segment above
/// it is R²·asin(50/R) − 50·13.
#[test]
fn rib_under_an_arc_that_bulges_past_its_points() {
    let m = metrics(&format!(
        "{PLATE}result = rib(part, [[0, 25], arc([15, 50], [100, 25])], 6, plane=XZ)\n"
    ));
    let r2: f64 = 2669.0;
    let segment = r2 * (50.0 / r2.sqrt()).asin() - 650.0;
    assert_close(m.volume, 10000.0 + 6.0 * (2000.0 + segment));
}

/// Review check: an arc that turns back across the growth direction between its named points
/// is reported as a turn-back, at the path.
#[test]
fn arc_that_turns_back_between_its_points_is_named() {
    let e = err(&format!(
        "{PLATE}r = rib(part, [[21.81, 49.74], arc([65, 34.02], [78.19, 70.26])], 6, plane=XZ, \
         direction=[0, -1])\n"
    ));
    assert!(e.message.contains("turns back"), "{e}");
    assert_eq!((e.line, e.col), (2, 15), "{e}");
}

/// T183: a spline that bulges above its named points still grows down to the part.
/// Region: the spline through [0, 10], [5, 20], [100, 10] (peak z ≈ 36.65 near x = 35.4, far
/// above the highest named point), then [100, 5], [0, 5]. Area 2276.8408154189437: build123d
/// `Spline` with the same points, face of that region, `BRepGProp.SurfaceProperties` (eps 1e-6
/// and 1e-9 agree). Cross-check, Green's theorem on the spline sampled at n parameter steps:
/// n = 2000 → 2276.8402930, n = 20000 → 2276.8408102 (error ∝ 1/n², converges to
/// 2276.8408154).
#[test]
fn rib_under_a_spline_that_bulges_past_its_points() {
    let m = metrics(&format!(
        "{PLATE}result = rib(part, [[0, 10], spline([[5, 20], [100, 10]])], 6, plane=XZ)\n"
    ));
    assert_close(m.volume, 10000.0 + 6.0 * 2276.8408154189437);
}

/// T183: a spline that turns back across the growth direction between its named points is
/// reported as a turn-back, at the path. build123d `Spline` through [20, 25], [50, 60],
/// [52, 30]: x rises to 52.88, then falls back to 52 (the named x rise: 20, 50, 52).
#[test]
fn spline_that_turns_back_between_its_points_is_named() {
    let e = err(&format!(
        "{PLATE}r = rib(part, [[20, 25], spline([[50, 60], [52, 30]])], 6, plane=XZ, \
         direction=[0, -1])\n"
    ));
    assert!(e.message.contains("turns back"), "{e}");
    assert_eq!((e.line, e.col), (2, 15), "{e}");
}

/// Review check: a rib that does meet the part but runs past its ends is not reported as a
/// rib that never meets the part.
#[test]
fn rib_past_the_part_ends_names_the_cause() {
    let e = err(&format!(
        "{PLATE}r = rib(part, [[-10, 25], [110, 25]], 6, plane=XZ)\n"
    ));
    assert!(!e.message.contains("never meets"), "{e}");
    assert!(e.message.contains("past"), "{e}");
}
