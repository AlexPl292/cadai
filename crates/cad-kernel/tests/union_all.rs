//! T144 acceptance checks (kernel part): `union_all` fuses many shapes in one boolean.
//!
//! Provenance of expected values: analytic.
//! - Boxes 2 × 2 × 2 at x = 0, 5, 10: disjoint, V = 3 · 8 = 24, 3 solids, x ∈ [0, 12].
//! - Boxes 2 × 2 × 2 at x = 0 and x = 1: overlap 1 × 2 × 2 = 4, V = 8 + 8 − 4 = 12, one
//!   solid, x ∈ [0, 3].
//! - 400 cylinders r 2, h 5 on a 10-pitch row: disjoint, V = 400 · π · 4 · 5 = 8000π.
//! - One shape: the union is the shape itself (V = 8).

use std::f64::consts::PI;

use cad_kernel::testing::boolean_runs;
use cad_kernel::{Kernel, OcctKernel, OcctShape};

const K: OcctKernel = OcctKernel;

fn assert_close(what: &str, got: f64, expected: f64) {
    let tol = 1e-7 * expected.abs().max(1.0);
    assert!(
        (got - expected).abs() <= tol,
        "{what}: got {got}, expected {expected}"
    );
}

fn cube_at(x: f64) -> OcctShape {
    let b = K.make_box(2.0, 2.0, 2.0).unwrap();
    K.translate(&b, [x, 0.0, 0.0]).unwrap()
}

#[test]
fn disjoint_shapes_keep_every_solid() {
    let shapes = [cube_at(0.0), cube_at(5.0), cube_at(10.0)];
    let refs: Vec<&OcctShape> = shapes.iter().collect();
    let r = K.union_all(&refs).unwrap();
    let m = K.metrics(&r).unwrap();
    assert!(m.valid);
    assert_eq!(m.solids, 3);
    assert_close("volume", m.volume, 24.0);
    assert_close("x min", m.bbox.min[0], 0.0);
    assert_close("x max", m.bbox.max[0], 12.0);
}

#[test]
fn overlapping_shapes_fuse_into_one_solid() {
    let shapes = [cube_at(0.0), cube_at(1.0)];
    let refs: Vec<&OcctShape> = shapes.iter().collect();
    let m = K.metrics(&K.union_all(&refs).unwrap()).unwrap();
    assert!(m.valid);
    assert_eq!(m.solids, 1);
    assert_close("volume", m.volume, 12.0);
    assert_close("x max", m.bbox.max[0], 3.0);
}

#[test]
fn one_shape_is_its_own_union() {
    let c = cube_at(0.0);
    let m = K.metrics(&K.union_all(&[&c]).unwrap()).unwrap();
    assert_eq!(m.solids, 1);
    assert_close("volume", m.volume, 8.0);
}

#[test]
fn no_shapes_is_an_error() {
    match K.union_all(&[]) {
        Ok(_) => panic!("an empty union must be an error"),
        Err(e) => assert!(!e.message.trim().is_empty()),
    }
}

#[test]
fn every_operand_keeps_its_tags() {
    let a = K.tagged(&cube_at(0.0), "left").unwrap();
    let b = K.tagged(&cube_at(5.0), "right").unwrap();
    let c = K.tagged(&cube_at(10.0), "far").unwrap();
    let r = K.union_all(&[&a, &b, &c]).unwrap();
    let faces = K.faces(&r).unwrap();
    for tag in ["left", "right", "far"] {
        let n = faces
            .iter()
            .filter(|f| f.tags.iter().any(|t| t == tag))
            .count();
        assert_eq!(n, 6, "faces tagged {tag:?}");
    }
}

/// Copy by copy, a plate with this row of holes took 35.7 s before T144 (release CLI; each
/// union re-intersects the growing result): 399 runs. The runs are counted, not timed: a
/// time depends on the machine's load (T210).
#[test]
fn a_row_of_400_cylinders_fuses_in_one_run() {
    let cyl = K.make_cylinder(2.0, 5.0).unwrap();
    let copies: Vec<OcctShape> = (0..400)
        .map(|i| K.translate(&cyl, [10.0 * i as f64, 0.0, 0.0]).unwrap())
        .collect();
    let refs: Vec<&OcctShape> = copies.iter().collect();
    let before = boolean_runs();
    let r = K.union_all(&refs).unwrap();
    let runs = boolean_runs() - before;
    let m = K.metrics(&r).unwrap();
    assert!(m.valid);
    assert_eq!(m.solids, 400);
    assert_close("volume", m.volume, 8000.0 * PI);
    assert_eq!(runs, 1, "boolean runs of the union of 400 cylinders");
}
