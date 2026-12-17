//! T003 acceptance checks: primitives, transforms, booleans, metrics.
//!
//! Provenance of expected values:
//! - "analytic": closed-form formula written next to the value.
//! - "oracle <file>": `uv run --project oracle python oracle/measure.py tests/oracle/<file>`
//!   (build123d 0.14.0). Used only for topology counts that depend on the B-Rep convention
//!   (seam edges, pole vertices); every volume, area and bbox is also analytic.

use std::f64::consts::PI;

use cad_kernel::{BBox, FaceTypeCounts, Kernel, KernelError, Metrics, OcctKernel, OcctShape};

const K: OcctKernel = OcctKernel;

fn assert_close(what: &str, got: f64, expected: f64, rel: f64) {
    let tol = rel * expected.abs().max(1.0);
    assert!(
        (got - expected).abs() <= tol,
        "{what}: got {got}, expected {expected} (tol {tol})"
    );
}

fn assert_bbox(got: BBox, min: [f64; 3], max: [f64; 3]) {
    for i in 0..3 {
        assert_close(&format!("bbox.min[{i}]"), got.min[i], min[i], 1e-9);
        assert_close(&format!("bbox.max[{i}]"), got.max[i], max[i], 1e-9);
    }
}

fn metrics(s: &OcctShape) -> Metrics {
    let m = K.metrics(s).expect("metrics");
    assert!(m.valid, "result must pass BRepCheck_Analyzer: {m:?}");
    m
}

fn err_text(r: Result<OcctShape, KernelError>, what: &str) -> String {
    match r {
        Ok(_) => panic!("{what} must be an error"),
        Err(e) => e.to_string(),
    }
}

fn assert_err_names(r: Result<OcctShape, KernelError>, what: &str, words: &[&str]) {
    let text = err_text(r, what);
    for w in words {
        assert!(
            text.contains(w),
            "{what}: error must contain {w:?}, got: {text}"
        );
    }
}

// ---------- primitives ----------

#[test]
fn box_metrics() {
    let m = metrics(&K.make_box(2.0, 3.0, 4.0).unwrap());
    // analytic: V = 2*3*4, A = 2(2*3 + 2*4 + 3*4)
    assert_close("volume", m.volume, 24.0, 1e-9);
    assert_close("area", m.area, 52.0, 1e-9);
    assert_bbox(m.bbox, [0.0, 0.0, 0.0], [2.0, 3.0, 4.0]);
    // analytic: a box has 1 solid, 6 planar faces, 12 edges, 8 vertices
    assert_eq!(
        (m.solids, m.faces, m.edges, m.vertices),
        (1, 6, 12, 8),
        "{m:?}"
    );
    assert_eq!(
        m.face_types,
        FaceTypeCounts {
            plane: 6,
            ..Default::default()
        }
    );
}

#[test]
fn cylinder_metrics() {
    let m = metrics(&K.make_cylinder(1.0, 2.0).unwrap());
    // analytic: V = pi r^2 h, A = 2 pi r h + 2 pi r^2, r = 1, h = 2
    assert_close("volume", m.volume, 2.0 * PI, 1e-9);
    assert_close("area", m.area, 6.0 * PI, 1e-9);
    assert_bbox(m.bbox, [-1.0, -1.0, 0.0], [1.0, 1.0, 2.0]);
    // oracle cyl.py: 3 faces, 3 edges (2 circles + seam), 2 vertices
    assert_eq!((m.solids, m.faces, m.edges, m.vertices), (1, 3, 3, 2));
    assert_eq!(
        m.face_types,
        FaceTypeCounts {
            plane: 2,
            cylinder: 1,
            ..Default::default()
        }
    );
}

#[test]
fn sphere_metrics() {
    let m = metrics(&K.make_sphere(2.0).unwrap());
    // analytic: V = 4/3 pi r^3, A = 4 pi r^2, r = 2
    assert_close("volume", m.volume, 32.0 * PI / 3.0, 1e-9);
    assert_close("area", m.area, 16.0 * PI, 1e-9);
    assert_bbox(m.bbox, [-2.0; 3], [2.0; 3]);
    // oracle sph.py: 1 face, 1 edge (seam), 2 vertices (poles)
    assert_eq!((m.solids, m.faces, m.edges, m.vertices), (1, 1, 1, 2));
    assert_eq!(
        m.face_types,
        FaceTypeCounts {
            sphere: 1,
            ..Default::default()
        }
    );
}

#[test]
fn frustum_metrics() {
    let m = metrics(&K.make_cone(2.0, 1.0, 3.0).unwrap());
    // analytic: V = pi h/3 (R^2 + R r + r^2) = pi (4 + 2 + 1) = 7 pi
    // A = pi (R + r) s + pi (R^2 + r^2), s = sqrt(h^2 + (R - r)^2) = sqrt(10)
    assert_close("volume", m.volume, 7.0 * PI, 1e-9);
    assert_close("area", m.area, 3.0 * PI * 10f64.sqrt() + 5.0 * PI, 1e-9);
    assert_bbox(m.bbox, [-2.0, -2.0, 0.0], [2.0, 2.0, 3.0]);
    // oracle cone.py: 3 faces, 3 edges, 2 vertices
    assert_eq!((m.solids, m.faces, m.edges, m.vertices), (1, 3, 3, 2));
    assert_eq!(
        m.face_types,
        FaceTypeCounts {
            plane: 2,
            cone: 1,
            ..Default::default()
        }
    );
}

#[test]
fn pointed_cone_metrics() {
    let m = metrics(&K.make_cone(2.0, 0.0, 3.0).unwrap());
    // analytic: V = pi R^2 h / 3 = 4 pi; A = pi R s + pi R^2, s = sqrt(13)
    assert_close("volume", m.volume, 4.0 * PI, 1e-9);
    assert_close("area", m.area, 2.0 * PI * 13f64.sqrt() + 4.0 * PI, 1e-9);
    // oracle apex.py: 2 faces (cone + base), 2 edges, 2 vertices
    assert_eq!((m.solids, m.faces, m.edges, m.vertices), (1, 2, 2, 2));
    assert_eq!(
        m.face_types,
        FaceTypeCounts {
            plane: 1,
            cone: 1,
            ..Default::default()
        }
    );
}

#[test]
fn zero_or_bad_size_primitives_are_err() {
    assert_err_names(
        K.make_cylinder(0.0, 2.0),
        "cylinder r=0",
        &["make_cylinder"],
    );
    assert_err_names(
        K.make_cylinder(1.0, 0.0),
        "cylinder h=0",
        &["make_cylinder"],
    );
    assert_err_names(
        K.make_cylinder(-1.0, 2.0),
        "cylinder r<0",
        &["make_cylinder", "radius"],
    );
    assert_err_names(
        K.make_cylinder(1.0, f64::INFINITY),
        "cylinder h=inf",
        &["make_cylinder", "height"],
    );
    assert_err_names(K.make_sphere(0.0), "sphere r=0", &["make_sphere"]);
    assert_err_names(
        K.make_sphere(f64::NAN),
        "sphere r=NaN",
        &["make_sphere", "radius"],
    );
    assert_err_names(K.make_cone(2.0, 1.0, 0.0), "cone h=0", &["make_cone"]);
    assert_err_names(K.make_cone(0.0, 0.0, 3.0), "cone r=0,0", &["make_cone"]);
    assert_err_names(
        K.make_cone(-2.0, 1.0, 3.0),
        "cone r<0",
        &["make_cone", "radius_bottom"],
    );
    assert_err_names(
        K.make_cone(1.0, 1.0, 3.0),
        "cone equal radii",
        &["make_cone", "make_cylinder"],
    );
}

// ---------- transforms ----------

#[test]
fn translate_moves_a_copy() {
    let b = K.make_box(2.0, 3.0, 4.0).unwrap();
    let t = K.translate(&b, [1.0, 2.0, 3.0]).unwrap();
    let m = metrics(&t);
    // analytic: bbox shifted by the offset, volume unchanged
    assert_bbox(m.bbox, [1.0, 2.0, 3.0], [3.0, 5.0, 7.0]);
    assert_close("volume", m.volume, 24.0, 1e-9);
    // the source shape is unchanged
    assert_bbox(metrics(&b).bbox, [0.0; 3], [2.0, 3.0, 4.0]);
}

#[test]
fn rotate_about_z_through_origin() {
    let b = K.make_box(2.0, 3.0, 4.0).unwrap();
    let m = metrics(&K.rotate(&b, [0.0; 3], [0.0, 0.0, 1.0], 90.0).unwrap());
    // analytic: (x, y) -> (-y, x); x in [0,2], y in [0,3] -> x' in [-3,0], y' in [0,2]
    // (oracle rot.py agrees)
    assert_bbox(m.bbox, [-3.0, 0.0, 0.0], [0.0, 2.0, 4.0]);
    assert_close("volume", m.volume, 24.0, 1e-9);
    assert_eq!(m.faces, 6);
}

#[test]
fn rotate_about_offset_axis() {
    let b = K.make_box(2.0, 3.0, 4.0).unwrap();
    let m = metrics(
        &K.rotate(&b, [1.0, 0.0, 0.0], [0.0, 0.0, 1.0], 90.0)
            .unwrap(),
    );
    // analytic: about the axis through (1, 0): (x, y) -> (1 - y, x - 1)
    // x in [0,2], y in [0,3] -> x' in [-2,1], y' in [-1,1]
    assert_bbox(m.bbox, [-2.0, -1.0, 0.0], [1.0, 1.0, 4.0]);
}

#[test]
fn bad_transforms_are_err() {
    let b = K.make_box(1.0, 1.0, 1.0).unwrap();
    assert_err_names(
        K.rotate(&b, [0.0; 3], [0.0; 3], 90.0),
        "rotate zero axis",
        &["rotate", "axis"],
    );
    assert_err_names(
        K.rotate(&b, [0.0; 3], [0.0, 0.0, 1.0], f64::NAN),
        "rotate NaN angle",
        &["rotate", "angle"],
    );
    assert_err_names(
        K.translate(&b, [f64::NAN, 0.0, 0.0]),
        "translate NaN",
        &["translate", "offset"],
    );
}

// ---------- booleans ----------

#[test]
fn box_minus_through_cylinder() {
    let b = K.make_box(10.0, 10.0, 10.0).unwrap();
    let c = K
        .translate(&K.make_cylinder(2.0, 20.0).unwrap(), [5.0, 5.0, -5.0])
        .unwrap();
    let m = metrics(&K.difference(&b, &c).unwrap());
    // analytic: V = 10^3 - pi 2^2 10 = 1000 - 40 pi
    // A = 6*100 - 2 * pi 2^2 + 2 pi 2 * 10 = 600 + 32 pi
    assert_close("volume", m.volume, 1000.0 - 40.0 * PI, 1e-9);
    assert_close("area", m.area, 600.0 + 32.0 * PI, 1e-9);
    assert_bbox(m.bbox, [0.0; 3], [10.0; 3]);
    // oracle hole.py: 7 faces, 15 edges, 10 vertices
    assert_eq!((m.solids, m.faces, m.edges, m.vertices), (1, 7, 15, 10));
    assert_eq!(
        m.face_types,
        FaceTypeCounts {
            plane: 6,
            cylinder: 1,
            ..Default::default()
        }
    );
}

#[test]
fn union_of_overlapping_boxes_is_one_clean_box() {
    let a = K.make_box(2.0, 2.0, 2.0).unwrap();
    let b = K.translate(&a, [1.0, 0.0, 0.0]).unwrap();
    let m = metrics(&K.union(&a, &b).unwrap());
    // analytic: the union is the box [0,3]x[0,2]x[0,2]: V = 12, A = 2(6 + 6 + 4) = 32
    assert_close("volume", m.volume, 12.0, 1e-9);
    assert_close("area", m.area, 32.0, 1e-9);
    assert_bbox(m.bbox, [0.0; 3], [3.0, 2.0, 2.0]);
    // analytic (oracle union.py agrees): coplanar faces are merged, so a plain box topology
    assert_eq!((m.solids, m.faces, m.edges, m.vertices), (1, 6, 12, 8));
}

#[test]
fn union_of_disjoint_solids_keeps_both() {
    let a = K.make_box(1.0, 1.0, 1.0).unwrap();
    let b = K.translate(&a, [5.0, 0.0, 0.0]).unwrap();
    let m = metrics(&K.union(&a, &b).unwrap());
    // analytic: 1 + 1, two separate solids
    assert_close("volume", m.volume, 2.0, 1e-9);
    assert_eq!(m.solids, 2);
    assert_bbox(m.bbox, [0.0; 3], [6.0, 1.0, 1.0]);
}

#[test]
fn intersection_of_overlapping_boxes() {
    let a = K.make_box(2.0, 2.0, 2.0).unwrap();
    let b = K.translate(&a, [1.0, 1.0, 1.0]).unwrap();
    let m = metrics(&K.intersection(&a, &b).unwrap());
    // analytic: [1,2]^3, V = 1
    assert_close("volume", m.volume, 1.0, 1e-9);
    assert_bbox(m.bbox, [1.0; 3], [2.0; 3]);
}

#[test]
fn sphere_intersect_octant_box() {
    let s = K.make_sphere(1.0).unwrap();
    let b = K.make_box(2.0, 2.0, 2.0).unwrap();
    let m = metrics(&K.intersection(&s, &b).unwrap());
    // analytic: one octant of the unit sphere: V = (4/3 pi)/8 = pi/6,
    // A = 4 pi / 8 + 3 * (pi / 4) = 5 pi / 4
    assert_close("volume", m.volume, PI / 6.0, 1e-9);
    assert_close("area", m.area, 5.0 * PI / 4.0, 1e-9);
    assert_bbox(m.bbox, [0.0; 3], [1.0; 3]);
    // oracle sphbox.py: 4 faces (3 planes + sphere), 6 edges, 4 vertices
    assert_eq!((m.solids, m.faces, m.edges, m.vertices), (1, 4, 6, 4));
    assert_eq!(
        m.face_types,
        FaceTypeCounts {
            plane: 3,
            sphere: 1,
            ..Default::default()
        }
    );
}

#[test]
fn difference_with_disjoint_tool_keeps_volume() {
    let a = K.make_box(1.0, 1.0, 1.0).unwrap();
    let far = K.translate(&a, [10.0, 0.0, 0.0]).unwrap();
    let m = metrics(&K.difference(&a, &far).unwrap());
    // analytic: nothing removed, V = 1
    assert_close("volume", m.volume, 1.0, 1e-9);
    assert_bbox(m.bbox, [0.0; 3], [1.0; 3]);
    assert_eq!((m.solids, m.faces), (1, 6));
}

#[test]
fn empty_boolean_results_are_err() {
    let a = K.make_box(1.0, 1.0, 1.0).unwrap();
    let far = K.translate(&a, [10.0, 0.0, 0.0]).unwrap();
    assert_err_names(
        K.intersection(&a, &far),
        "disjoint intersection",
        &["intersection", "empty"],
    );
    assert_err_names(K.difference(&a, &a), "a - a", &["difference", "empty"]);
}

#[test]
fn operands_are_unchanged_by_booleans() {
    let a = K.make_box(2.0, 2.0, 2.0).unwrap();
    let b = K.translate(&a, [1.0, 0.0, 0.0]).unwrap();
    K.union(&a, &b).unwrap();
    K.difference(&a, &b).unwrap();
    // analytic: operands keep their own volume
    assert_close("a volume", metrics(&a).volume, 8.0, 1e-9);
    assert_close("b volume", metrics(&b).volume, 8.0, 1e-9);
}

#[test]
fn invalid_result_is_err_with_hint() {
    // OCCT builds a cylinder of radius 1e-8 without an exception, but
    // BRepCheck_Analyzer rejects the result (observed in review of T003).
    assert_err_names(
        K.make_cylinder(1e-8, 1.0),
        "tiny cylinder",
        &["make_cylinder", "BRepCheck_Analyzer", "too small"],
    );
}

#[test]
fn nearly_equal_cone_radii_suggest_cylinder() {
    assert_err_names(
        K.make_cone(1.0, 1.0 + 1e-12, 3.0),
        "cone nearly equal radii",
        &["make_cone", "make_cylinder"],
    );
}

#[test]
fn huge_numbers_print_short_in_errors() {
    let text = err_text(K.make_box(1e300, 1.0, 1.0), "box 1e300");
    assert!(text.contains("1e300"), "got: {text}");
    assert!(
        text.len() < 400,
        "error is too long ({} chars): {text}",
        text.len()
    );
}
