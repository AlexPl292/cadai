//! T222 acceptance checks: a fillet of a pocket that a hub wall closes on one side works when
//! the cut left the hub wall in several faces, or with its seam inside the pocket.
//!
//! Provenance of the volumes: quadrature with no CAD kernel, below (`Shape2`). The pocket is the
//! rectangle [0, 30] × [-4, 4] outside the hub circle R 11, floor at z = 3. A round of radius 1
//! in a vertical corner fills a region of the plane:
//! - at the hub: between the wall y = 4, the hub circle and the circle of radius 1 that touches
//!   both from the pocket side. Its centre is 12 from the axis at y = 3, so x = √135; it
//!   touches the hub at y = 3·11/12 = 2.75;
//! - at x = 30: between the walls and the circle around (29, 3), area 1 − π/4.
//!
//! The part above a point of the pocket is 7 high in A (flat top, z = 10). In B the top is the
//! cone from (ρ 40, z 6) to (ρ 11, z 18): the height is 15 − (ρ − 11)·12/29. The integrals use
//! Simpson's rule with y = 3 + sin t on the rounds; the constants (issue #222) agree to 1e-9
//! relative with a second program in Python.

use std::f64::consts::{FRAC_PI_2, PI};

use cad_kernel::{set_self_check_budget, step_check, GeomKind, Kernel, Metrics, OcctKernel};
use cad_lang::{eval, Session};

const ANGLES: [u32; 7] = [0, 10, 60, 90, 120, 180, 240];

/// The hub on a flat disc; `hub` turns the hub's cylinder, `pocket` the pocket (degrees).
fn flat(hub: u32, pocket: u32, result: &str) -> String {
    format!(
        "body = cylinder(40, 10) + cylinder(11, 22).rotate({hub}, Z)\n{}",
        cut(pocket, result)
    )
}

/// The hub on a cone.
fn conical(body: u32, pocket: u32, result: &str) -> String {
    format!(
        "s = polygon([[0, 0], [40, 0], [40, 6], [11, 18], [11, 22], [0, 22]], plane=XZ)\n\
         body = revolve(s).rotate({body}, Z)\n{}",
        cut(pocket, result)
    )
}

fn cut(pocket: u32, result: &str) -> String {
    format!(
        "pk = extrude(rect(30, 8).move(0, -4) - circle(11), 20).move(0, 0, 3).rotate({pocket}, Z)\n\
         p = body - pk\n\
         result = {result}\n"
    )
}

const FLAT_CORNERS: &str = "p.edges(\"|Z\", created_by=pk, max_x=100).fillet(1)";
const CONE_CORNERS: &str = "p.edges(\"|Z\", created_by=pk, max_z=18.1).fillet(1)";
const RIM: &str = "p.edges(min_x=5, max_x=30.5, min_z=3.5, max_z=18.5).fillet(1)";

fn metrics(src: &str) -> Metrics {
    match eval(&OcctKernel, src) {
        Ok(m) => OcctKernel.metrics(m.result()).unwrap(),
        Err(e) => panic!("expected success for {src:?}, got: {e}"),
    }
}

fn simpson(f: impl Fn(f64) -> f64, a: f64, b: f64) -> f64 {
    let n = 400;
    let h = (b - a) / f64::from(n);
    let inner: f64 = (1..n)
        .map(|i| if i % 2 == 1 { 4.0 } else { 2.0 } * f(a + f64::from(i) * h))
        .sum();
    h / 3.0 * (f(a) + inner + f(b))
}

/// The volume over the pocket, over one corner round at the hub and over one at x = 30, for
/// a height that depends on the distance from the axis.
struct Shape2 {
    pocket: f64,
    hub_corner: f64,
    end_corner: f64,
}

fn over(height: impl Fn(f64) -> f64) -> Shape2 {
    let at = |x: f64, y: f64| height(x.hypot(y));
    let hub_x = |y: f64| (121.0 - y * y).sqrt();
    Shape2 {
        pocket: simpson(|y| simpson(|x| at(x, y), hub_x(y), 30.0), -4.0, 4.0),
        hub_corner: simpson(
            |t| {
                let y = 3.0 + t.sin();
                t.cos() * simpson(|x| at(x, y), hub_x(y), 135f64.sqrt() - t.cos())
            },
            (-0.25f64).asin(),
            FRAC_PI_2,
        ),
        end_corner: simpson(
            |t| t.cos() * simpson(|y| at(29.0 + t.sin(), y), 3.0 + t.cos(), 4.0),
            0.0,
            FRAC_PI_2,
        ),
    }
}

/// The volume of A before the pocket and what the pocket and its rounds change.
fn flat_volumes() -> (f64, Shape2) {
    (PI * (1600.0 * 10.0 + 121.0 * 12.0), over(|_| 7.0))
}

/// The same for B: a disc, a cone frustum and the hub.
fn cone_volumes() -> (f64, Shape2) {
    let frustum = PI * 12.0 / 3.0 * (1600.0 + 440.0 + 121.0);
    (
        PI * (1600.0 * 6.0 + 121.0 * 4.0) + frustum,
        over(|rho| 15.0 - (rho - 11.0) * 12.0 / 29.0),
    )
}

fn four_corners(s: &Shape2) -> f64 {
    2.0 * s.hub_corner + 2.0 * s.end_corner
}

fn assert_constant(formula: f64, constant: f64) {
    assert!(
        (formula - constant).abs() <= 1e-9 * constant,
        "formula {formula}, constant {constant}"
    );
}

fn assert_volume(what: &str, m: &Metrics, want: f64) {
    assert!(m.valid, "{what}: valid");
    assert_eq!(m.solids, 1, "{what}: one solid");
    assert!(
        (m.volume - want).abs() <= 1e-6 * want,
        "{what}: got {}, expected {want}",
        m.volume
    );
}

/// The volume, a triangle mesh of every face, and the STEP round trip.
fn assert_exports(what: &str, src: &str, want: f64) {
    let model = eval(&OcctKernel, src).unwrap_or_else(|e| panic!("{what}: {e}"));
    let shape = model.result();
    assert_volume(what, &OcctKernel.metrics(shape).unwrap(), want);
    for (i, mesh) in OcctKernel
        .face_meshes(shape, 0.05)
        .unwrap()
        .iter()
        .enumerate()
    {
        assert!(!mesh.triangles.is_empty(), "{what}: face {i} has no mesh");
    }
    let dir = std::env::temp_dir().join(format!("cadai-t222-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join(format!("{}.step", what.replace(' ', "-")));
    OcctKernel.export_step(shape, &path).unwrap();
    let trip = step_check::step_roundtrip(&OcctKernel, shape, &path);
    std::fs::remove_file(&path).unwrap();
    trip.unwrap_or_else(|e| panic!("{what}: STEP round trip: {e}"));
}

#[test]
fn flat_pocket_at_every_angle() {
    let (disc, s) = flat_volumes();
    let want = disc - s.pocket + four_corners(&s);
    assert_constant(want, 53757.99850755);
    for angle in ANGLES {
        let m = metrics(&flat(0, angle, FLAT_CORNERS));
        assert_volume(&format!("pocket at {angle}"), &m, want);
    }
}

#[test]
fn flat_pocket_with_the_hub_turned() {
    let (disc, s) = flat_volumes();
    let want = disc - s.pocket + four_corners(&s);
    for angle in ANGLES {
        let m = metrics(&flat(angle, 0, FLAT_CORNERS));
        assert_volume(&format!("hub at {angle}"), &m, want);
    }
}

#[test]
fn hub_on_a_cone_at_every_angle() {
    let (body, s) = cone_volumes();
    let want = body - s.pocket + four_corners(&s);
    assert_constant(want, 57147.86305);
    for angle in ANGLES {
        let m = metrics(&conical(0, angle, CONE_CORNERS));
        assert_volume(&format!("pocket at {angle}"), &m, want);
    }
}

/// At these angles the cone's seam meets the pocket rim within 1 mm of the corner at the hub,
/// so the rim has a vertex there that the round runs over.
#[test]
fn the_seam_of_the_cone_next_to_the_corner() {
    let (body, s) = cone_volumes();
    let want = body - s.pocket + four_corners(&s);
    for angle in [20, 21, 339, 340] {
        let m = metrics(&conical(0, angle, CONE_CORNERS));
        assert_volume(&format!("pocket at {angle}"), &m, want);
    }
}

#[test]
fn hub_on_a_cone_the_two_corners_at_the_hub() {
    let (body, s) = cone_volumes();
    assert_constant(body - s.pocket, 57132.52557);
    let want = body - s.pocket + 2.0 * s.hub_corner;
    assert_constant(want, 57144.80224);
    for angle in ANGLES {
        // The part is turned back after the cut, so `max_x` selects the hub side.
        let src = conical(
            0,
            angle,
            "p.edges(\"|Z\", created_by=pk, max_z=18.1, max_x=12).fillet(1)",
        )
        .replace(
            "p = body - pk",
            &format!("p = (body - pk).rotate(-{angle}, Z)"),
        );
        let m = metrics(&src);
        assert_volume(&format!("pocket at {angle}"), &m, want);
    }
}

/// The pocket [0, 30] × [-15, 15] takes half of the hub wall, so the free side of the hub is as
/// wide as the pocket side. Rounds of radius 2: four square corners, and two at (0, ±11)
/// between the wall x = 0 and the hub, whose circle has its centre 13 from the axis at x = 2 and
/// touches the hub at x = 2·11/13. With x = 2 − 2·sin t the region there is
/// ∫ (√165 − 2·cos t − √(121 − x²)) dx.
#[test]
fn pocket_over_half_of_the_hub_wall() {
    let at_hub = simpson(
        |t| {
            let x = 2.0 - 2.0 * t.sin();
            2.0 * t.cos() * (165f64.sqrt() - 2.0 * t.cos() - (121.0 - x * x).sqrt())
        },
        (2.0f64 / 13.0).asin(),
        FRAC_PI_2,
    );
    let pocket = 900.0 - 60.5 * PI - 4.0 * 4.0 * (1.0 - PI / 4.0) - 2.0 * at_hub;
    let want = PI * (16000.0 + 121.0 * 12.0) - 7.0 * pocket;
    for angle in [0, 60, 180] {
        let m = metrics(&format!(
            "body = cylinder(40, 10) + cylinder(11, 22)\n\
             pk = extrude(rect(30, 30).move(0, -15) - circle(11), 20).move(0, 0, 3).rotate({angle}, Z)\n\
             p = body - pk\n\
             result = p.edges(\"|Z\", created_by=pk, max_z=10.1).fillet(2)\n"
        ));
        assert_volume(&format!("pocket at {angle}"), &m, want);
    }
}

/// A chamfer of the same edges does not depend on the pocket's angle. Provenance: plane
/// geometry. A chamfer of 1 at x = 30 fills a triangle of area 1/2. At the hub it fills the
/// triangle of the corner P = (√105, 4), the point A = P + (1, 0) on the wall and the point Q
/// on the hub circle 1 away from P (chord), less the circle segment over PQ, which is hub.
#[test]
fn chamfer_with_the_seam_in_the_pocket() {
    let (body, s) = flat_volumes();
    let half_step = (0.5f64 / 11.0).asin();
    let q_y = 11.0 * ((4.0f64 / 11.0).asin() - 2.0 * half_step).sin();
    let segment = 121.0 / 2.0 * (2.0 * half_step - (2.0 * half_step).sin());
    let at_hub = (4.0 - q_y) / 2.0 - segment;
    let want = body - s.pocket + 7.0 * (2.0 * at_hub + 2.0 * 0.5);
    let corners = "p.edges(\"|Z\", created_by=pk, max_x=100).chamfer(1)";
    for angle in [0, 10, 180] {
        assert_volume(
            &format!("pocket at {angle}"),
            &metrics(&flat(0, angle, corners)),
            want,
        );
    }
}

/// The hub's seam lies in the pocket and the cone's does not.
#[test]
fn hub_and_cone_seams_at_different_angles() {
    let (body, s) = cone_volumes();
    let want = body - s.pocket + four_corners(&s);
    for (cone, hub) in [(90, 0), (0, 90), (90, 90)] {
        let m = metrics(&format!(
            "s = polygon([[0, 0], [40, 0], [40, 6], [11, 18], [0, 18]], plane=XZ)\n\
             body = revolve(s).rotate({cone}, Z) + cylinder(11, 22).rotate({hub}, Z)\n{}",
            cut(0, CONE_CORNERS)
        ));
        assert_volume(&format!("cone at {cone}, hub at {hub}"), &m, want);
    }
}

/// The corners with the pocket rim on the cone. The reference is the same selection on a body
/// whose hub is added after the pocket, so its wall is whole; OCCT rounds that one directly.
#[test]
fn corners_and_rim_on_the_cone() {
    let reference = metrics(&format!(
        "s = polygon([[0, 0], [40, 0], [40, 6], [11, 18], [0, 18]], plane=XZ)\n\
         pk = extrude(rect(30, 8).move(0, -4), 20).move(0, 0, 3)\n\
         p = revolve(s) - pk + cylinder(11, 22).rotate(180, Z)\n\
         result = {RIM}\n"
    ));
    assert!(reference.valid);
    for angle in [0, 10, 180] {
        assert_volume(
            &format!("body at {angle}"),
            &metrics(&conical(angle, 0, RIM)),
            reference.volume,
        );
    }
}

#[test]
fn three_pockets_in_one_statement() {
    let three = |body: &str, max_z: f64| {
        format!(
            "{body}\n\
             pk = extrude(rect(30, 8).move(0, -4) - circle(11), 20).move(0, 0, 3)\n\
             p = body - pk - pk.rotate(120, Z) - pk.rotate(240, Z)\n\
             result = p.edges(\"|Z\", created_by=pk, max_z={max_z}).fillet(1)\n"
        )
    };
    let (disc, s) = flat_volumes();
    let want = disc + 3.0 * (four_corners(&s) - s.pocket);
    assert_constant(want, 51619.8455417);
    assert_exports(
        "three flat",
        &three("body = cylinder(40, 10) + cylinder(11, 22)", 10.1),
        want,
    );
    let (body, s) = cone_volumes();
    let want = body + 3.0 * (four_corners(&s) - s.pocket);
    assert_constant(want, 53772.0947270);
    assert_exports(
        "three on a cone",
        &three(
            "s = polygon([[0, 0], [40, 0], [40, 6], [11, 18], [11, 22], [0, 22]], plane=XZ)\n\
             body = revolve(s)",
            18.1,
        ),
        want,
    );
}

#[test]
fn results_mesh_and_pass_the_step_round_trip() {
    let (disc, s) = flat_volumes();
    let want = disc - s.pocket + four_corners(&s);
    for angle in [0, 60] {
        assert_exports(
            &format!("flat {angle}"),
            &flat(0, angle, FLAT_CORNERS),
            want,
        );
    }
    let (body, s) = cone_volumes();
    let want = body - s.pocket + four_corners(&s);
    for angle in [0, 60] {
        assert_exports(
            &format!("cone {angle}"),
            &conical(0, angle, CONE_CORNERS),
            want,
        );
    }
    let src = conical(0, 0, RIM);
    let rim = metrics(&src).volume;
    assert_exports("cone rim", &src, rim);
}

/// The tags of the part go through the fillet: the pocket's three walls and its floor keep
/// `pk`, and the four rounds are the fillet's.
#[test]
fn tags_go_through_the_fillet() {
    for src in [flat(0, 0, FLAT_CORNERS), conical(0, 60, CONE_CORNERS)] {
        let model = eval(&OcctKernel, &src).unwrap_or_else(|e| panic!("{e}"));
        let faces = OcctKernel.faces(model.result()).unwrap();
        let tagged = |tag: &str, kind: GeomKind| {
            faces
                .iter()
                .filter(|f| f.kind == kind && f.tags.iter().any(|t| t == tag))
                .count()
        };
        assert_eq!(tagged("pk", GeomKind::Plane), 4, "{src}");
        assert_eq!(tagged("result", GeomKind::Cylinder), 4, "{src}");
        assert_eq!(tagged("result", GeomKind::Plane), 0, "{src}");
    }
}

/// The lines along Z of `shape` that carry the tag `pk`, centre below `max_z`.
fn pocket_lines(shape: &<OcctKernel as Kernel>::Shape, max_z: f64) -> Vec<usize> {
    OcctKernel
        .edges(shape)
        .unwrap()
        .iter()
        .enumerate()
        .filter(|(_, e)| {
            e.kind == GeomKind::Line
                && e.tags.iter().any(|t| t == "pk")
                && e.center[2] < max_z
                && e.direction.is_some_and(|d| d[2].abs() > 0.999)
        })
        .map(|(i, _)| i)
        .collect()
}

/// The part before the fillet does not change (true before T222 too): `created_by=pk` selects
/// the 4 vertical pocket edges.
#[test]
fn created_by_still_selects_the_vertical_edges() {
    for angle in [0, 60] {
        for src in [flat(0, angle, "p"), conical(0, angle, "p")] {
            let model = eval(&OcctKernel, &src).unwrap_or_else(|e| panic!("{e}"));
            assert_eq!(pocket_lines(model.result(), 12.0).len(), 4, "{src}");
        }
    }
}

/// Two rounds of radius 5 do not fit in a pocket that is 8 wide.
#[test]
fn a_radius_that_does_not_fit_is_an_error() {
    for src in [
        flat(0, 0, "p.edges(\"|Z\", created_by=pk).fillet(5)"),
        flat(0, 60, "p.edges(\"|Z\", created_by=pk).fillet(5)"),
    ] {
        let error = match eval(&OcctKernel, &src) {
            Ok(_) => panic!("expected an error for {src}"),
            Err(e) => e.to_string(),
        };
        assert!(error.contains("`fillet` in `result` failed"), "{error}");
    }
}

/// A thin pin stands on the pocket floor where the round fills the corner at the hub, and
/// rises 4 above the top. An error is fine; a solid without the pin is not.
#[test]
fn a_round_does_not_drop_a_pin_in_the_corner() {
    let (disc, s) = flat_volumes();
    let pin_top = 4.0 * PI * 0.2 * 0.2;
    let least = disc - s.pocket + four_corners(&s) + pin_top;
    for angle in [0, 60] {
        let src = flat(0, angle, FLAT_CORNERS).replace(
            "p = body - pk",
            &format!("p = body - pk + cylinder(0.2, 12).move(10.7, 3.6, 2).rotate({angle}, Z)"),
        );
        if let Ok(m) = eval(&OcctKernel, &src) {
            let volume = OcctKernel.metrics(m.result()).unwrap().volume;
            assert!(
                volume >= least - 0.05,
                "pocket at {angle}: the pin is gone: {volume}, at least {least}"
            );
        }
    }
}

/// The fillet that needs the rebuilt wall checks its result for self-intersections. When that
/// check stops on its budget (0 s here), the observation says so, as for a sweep or a loft; a
/// finished check gives no note.
#[test]
fn a_stopped_self_intersection_check_gives_a_note() {
    let observe = |result: &str, budget: Option<f64>| {
        set_self_check_budget(budget);
        let out = Session::new(&OcctKernel).eval(&flat(0, 0, result));
        set_self_check_budget(None);
        out.unwrap_or_else(|e| panic!("{e}"))
    };
    let note = "self-intersection check skipped (too slow)";
    for result in [FLAT_CORNERS, &FLAT_CORNERS.replace("fillet", "chamfer")] {
        let obs = observe(result, Some(0.0));
        assert_eq!(obs.matches(note).count(), 1, "{result}:\n{obs}");
        let obs = observe(result, None);
        assert!(!obs.contains(note), "{result}:\n{obs}");
    }
}

/// OCCT writes a tolerance of 33 into a vertex of its input when this fillet fails. The part
/// must not keep it: every later operation on the part reads it.
#[test]
fn a_fillet_leaves_the_tolerances_of_its_input() {
    let model = eval(&OcctKernel, &conical(0, 0, "p")).unwrap_or_else(|e| panic!("{e}"));
    let part = model.result();
    let before = OcctKernel.max_tolerance(part).unwrap();
    let corners = pocket_lines(part, 12.0);
    assert_eq!(corners.len(), 4);
    let _ = OcctKernel.fillet(part, &corners, 1.0, "round");
    let after = OcctKernel.max_tolerance(part).unwrap();
    assert!(after <= before.max(1e-5), "before {before}, after {after}");
}
