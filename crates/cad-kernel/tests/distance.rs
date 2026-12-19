//! T149 acceptance checks (kernel part): `min_distance` between shapes, faces, edges and
//! vertices.
//!
//! Provenance of expected values: analytic.
//! - Two 10 mm cubes, the second moved by +20 along X: gap 20 − 10 = 10.
//! - Box 10 × 20 × 30: faces x = 0 and x = 10 are 10 apart; faces x = 10 and y = 20 share an
//!   edge (0).
//! - Vertex (13, 14, 5) to the face x = 10 (y, z in [0, 10]) of a 10 mm cube: nearest point
//!   (10, 10, 5), distance √(3² + 4²) = 5.
//! - Vertices (0, 0, 0) and (3, 4, 12): √(9 + 16 + 144) = 13.
//! - Edge x = 0, y = 0 and edge x = 10, y = 10 of a 10 mm cube (both along Z): √200 = 14.1421.
//! - Cylinder r 10 minus coaxial cylinder r 6: inner and outer side faces are 10 − 6 = 4 apart.

use cad_kernel::{DistPart, Kernel, OcctKernel, SubShape};

const K: OcctKernel = OcctKernel;

fn close(got: f64, want: f64) {
    assert!((got - want).abs() < 1e-6, "got {got}, want {want}");
}

fn face_with_normal(faces: &[SubShape], n: [f64; 3]) -> usize {
    faces
        .iter()
        .position(|f| {
            f.normal
                .is_some_and(|m| (0..3).all(|i| (m[i] - n[i]).abs() < 1e-9))
        })
        .expect("face with that normal")
}

#[test]
fn two_shapes() {
    let a = K.make_box(10.0, 10.0, 10.0).unwrap();
    let b = K.translate(&a, [20.0, 0.0, 0.0]).unwrap();
    close(
        K.min_distance(&a, DistPart::Whole, &b, DistPart::Whole)
            .unwrap(),
        10.0,
    );
}

#[test]
fn faces_of_one_box() {
    let b = K.make_box(10.0, 20.0, 30.0).unwrap();
    let faces = K.faces(&b).unwrap();
    let x0 = face_with_normal(&faces, [-1.0, 0.0, 0.0]);
    let x1 = face_with_normal(&faces, [1.0, 0.0, 0.0]);
    let y1 = face_with_normal(&faces, [0.0, 1.0, 0.0]);
    close(
        K.min_distance(&b, DistPart::Face(x0), &b, DistPart::Face(x1))
            .unwrap(),
        10.0,
    );
    close(
        K.min_distance(&b, DistPart::Face(x1), &b, DistPart::Face(y1))
            .unwrap(),
        0.0,
    );
}

#[test]
fn vertex_to_face_and_vertex_to_vertex() {
    let b = K.make_box(10.0, 10.0, 10.0).unwrap();
    let x1 = face_with_normal(&K.faces(&b).unwrap(), [1.0, 0.0, 0.0]);
    let v = K.make_vertex([13.0, 14.0, 5.0]).unwrap();
    close(
        K.min_distance(&v, DistPart::Whole, &b, DistPart::Face(x1))
            .unwrap(),
        5.0,
    );
    let o = K.make_vertex([0.0, 0.0, 0.0]).unwrap();
    let p = K.make_vertex([3.0, 4.0, 12.0]).unwrap();
    close(
        K.min_distance(&o, DistPart::Whole, &p, DistPart::Whole)
            .unwrap(),
        13.0,
    );
}

#[test]
fn opposite_vertical_edges_of_a_cube() {
    let b = K.make_box(10.0, 10.0, 10.0).unwrap();
    let edges = K.edges(&b).unwrap();
    let at = |x: f64, y: f64| {
        edges
            .iter()
            .position(|e| {
                e.direction.is_some_and(|d| d[2].abs() > 0.999)
                    && (e.center[0] - x).abs() < 1e-9
                    && (e.center[1] - y).abs() < 1e-9
            })
            .expect("vertical edge")
    };
    close(
        K.min_distance(
            &b,
            DistPart::Edge(at(0.0, 0.0)),
            &b,
            DistPart::Edge(at(10.0, 10.0)),
        )
        .unwrap(),
        200f64.sqrt(),
    );
}

#[test]
fn coaxial_cylinder_faces_are_the_wall_apart() {
    let outer = K.make_cylinder(10.0, 20.0).unwrap();
    let inner = K.make_cylinder(6.0, 20.0).unwrap();
    let tube = K.difference(&outer, &inner).unwrap();
    let faces = K.faces(&tube).unwrap();
    let cyl = |r: f64| {
        faces
            .iter()
            .position(|f| f.radius.is_some_and(|x| (x - r).abs() < 1e-9) && f.normal.is_none())
            .expect("cylinder face")
    };
    close(
        K.min_distance(
            &tube,
            DistPart::Face(cyl(6.0)),
            &tube,
            DistPart::Face(cyl(10.0)),
        )
        .unwrap(),
        4.0,
    );
}

#[test]
fn bad_index_is_an_error() {
    let b = K.make_box(10.0, 10.0, 10.0).unwrap();
    let e = K
        .min_distance(&b, DistPart::Face(99), &b, DistPart::Whole)
        .unwrap_err();
    assert!(e.to_string().contains("99"), "{e}");
}
