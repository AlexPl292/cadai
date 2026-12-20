//! T162 checks: `face_meshes` gives one outward mesh per face, in the order of `faces`.
//!
//! Provenance (analytic): a mesh triangle area is ½|(b − a) × (c − a)|. A planar face mesh
//! covers the face exactly, so its area equals the face area. A curved face mesh lies within
//! the deflection `d` of the surface: its area is within A·d/R-order of the face area, far
//! below 1 % at d = 0.01 on R = 10.

use cad_kernel::{Kernel, Mesh, OcctKernel};

const K: OcctKernel = OcctKernel;

fn sub(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn cross(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

/// Area-weighted normal sum and area of `m`.
fn normal_and_area(m: &Mesh) -> ([f64; 3], f64) {
    let mut n = [0.0; 3];
    let mut area = 0.0;
    for t in &m.triangles {
        let [a, b, c] = t.map(|i| m.positions[i as usize]);
        let w = cross(sub(b, a), sub(c, a));
        for i in 0..3 {
            n[i] += w[i] / 2.0;
        }
        area += (w[0] * w[0] + w[1] * w[1] + w[2] * w[2]).sqrt() / 2.0;
    }
    (n, area)
}

#[test]
fn box_gives_one_mesh_per_face_with_the_face_normal_and_area() {
    let b = K.make_box(10.0, 20.0, 30.0).unwrap();
    let faces = K.faces(&b).unwrap();
    let meshes = K.face_meshes(&b, 0.01).unwrap();
    assert_eq!(meshes.len(), faces.len());
    for (f, m) in faces.iter().zip(&meshes) {
        let (n, area) = normal_and_area(m);
        assert!((area - f.size).abs() < 1e-9, "area {area} vs {}", f.size);
        let normal = f.normal.expect("planar face");
        for i in 0..3 {
            // The summed normal of a flat outward mesh is the outward normal times the area.
            assert!(
                (n[i] - normal[i] * f.size).abs() < 1e-9,
                "{n:?} vs {normal:?}"
            );
        }
    }
}

#[test]
fn sphere_mesh_points_outward_and_covers_the_sphere() {
    let s = K.make_sphere(10.0).unwrap();
    let faces = K.faces(&s).unwrap();
    let meshes = K.face_meshes(&s, 0.01).unwrap();
    assert_eq!(meshes.len(), faces.len());
    let mut area = 0.0;
    for m in &meshes {
        for t in &m.triangles {
            let [a, b, c] = t.map(|i| m.positions[i as usize]);
            let w = cross(sub(b, a), sub(c, a));
            let centre = [0, 1, 2].map(|i| (a[i] + b[i] + c[i]) / 3.0);
            // Outward: the normal points away from the centre at the origin. A zero-area
            // triangle (OCCT puts some at the poles) has no direction.
            let w_len = (w[0] * w[0] + w[1] * w[1] + w[2] * w[2]).sqrt();
            if w_len > 1e-12 {
                assert!(w[0] * centre[0] + w[1] * centre[1] + w[2] * centre[2] > 0.0);
            }
        }
        area += normal_and_area(m).1;
    }
    // Sphere area 4πR².
    let exact = 4.0 * std::f64::consts::PI * 100.0;
    assert!((area - exact).abs() / exact < 0.01, "{area} vs {exact}");
}

#[test]
fn bad_tolerance_is_an_error() {
    let b = K.make_box(1.0, 1.0, 1.0).unwrap();
    assert!(K.face_meshes(&b, 0.0).is_err());
    assert!(K.face_meshes(&b, f64::NAN).is_err());
}
