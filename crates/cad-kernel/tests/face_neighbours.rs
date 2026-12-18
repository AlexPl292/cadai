//! T068 acceptance checks (kernel part): `face_neighbours` lists the faces that share an edge
//! with a face.
//!
//! Provenance of expected values: analytic. A box face shares one edge with each of the four
//! faces whose normals are perpendicular to its own, and no edge with the opposite face. The
//! top cap of a cylinder shares its circle edge with the side face only.

use cad_kernel::{Kernel, OcctKernel};

const K: OcctKernel = OcctKernel;

fn index_with_normal(faces: &[cad_kernel::SubShape], n: [f64; 3]) -> usize {
    faces
        .iter()
        .position(|f| {
            f.normal
                .is_some_and(|m| (0..3).all(|i| (m[i] - n[i]).abs() < 1e-9))
        })
        .expect("face with that normal")
}

#[test]
fn box_top_has_the_four_side_faces_as_neighbours() {
    let b = K.make_box(10.0, 20.0, 30.0).unwrap();
    let faces = K.faces(&b).unwrap();
    let top = index_with_normal(&faces, [0.0, 0.0, 1.0]);
    let mut want: Vec<usize> = [
        [1.0, 0.0, 0.0],
        [-1.0, 0.0, 0.0],
        [0.0, 1.0, 0.0],
        [0.0, -1.0, 0.0],
    ]
    .iter()
    .map(|&n| index_with_normal(&faces, n))
    .collect();
    want.sort_unstable();
    assert_eq!(K.face_neighbours(&b, top).unwrap(), want);
}

#[test]
fn cylinder_cap_has_only_the_side_face_as_neighbour() {
    let c = K.make_cylinder(5.0, 10.0).unwrap();
    let faces = K.faces(&c).unwrap();
    let top = index_with_normal(&faces, [0.0, 0.0, 1.0]);
    let side = faces
        .iter()
        .position(|f| f.kind == cad_kernel::GeomKind::Cylinder)
        .unwrap();
    assert_eq!(K.face_neighbours(&c, top).unwrap(), vec![side]);
}

#[test]
fn face_index_out_of_range_is_an_error() {
    let b = K.make_box(1.0, 1.0, 1.0).unwrap();
    let e = K.face_neighbours(&b, 6).unwrap_err();
    assert!(e.message.contains("out of range"), "{e}");
}
