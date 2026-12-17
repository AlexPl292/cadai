//! T006 acceptance checks (kernel part): fillet and chamfer on edges given as indices into
//! `Kernel::edges`.
//!
//! Provenance of expected values: analytic.
//! - Box 20 × 20 × 10, 4 vertical edges filleted with r = 3: each corner loses the square
//!   r² minus the quarter disc πr²/4, so V = 10·(400 − 4·(9 − 9π/4)) = 3640 + 90π.
//!   Faces: 6 planes + 4 quarter cylinders (area (π/2)·3·10 = 15π each).
//! - Same box, 4 vertical edges chamfered with d = 2: each corner loses the triangle d²/2 = 2,
//!   so V = 10·(400 − 8) = 3920. Faces: 10 planes; chamfer face area 2√2·10.
//! - Cube 10, one edge filleted with r = 2: V = 1000 − 10·(4 − π) = 960 + 10π.

use std::f64::consts::PI;

use cad_kernel::{GeomKind, Kernel, OcctKernel, OcctShape, SubShape};

const K: OcctKernel = OcctKernel;

fn close(a: f64, b: f64) -> bool {
    (a - b).abs() <= 1e-6 * b.abs().max(1.0)
}

/// Indices of the line edges parallel to Z.
fn vertical_edges(s: &OcctShape) -> Vec<usize> {
    K.edges(s)
        .unwrap()
        .iter()
        .enumerate()
        .filter(|(_, e)| e.direction.is_some_and(|d| d[2].abs() > 1.0 - 1e-9))
        .map(|(i, _)| i)
        .collect()
}

fn with_tag<'a>(items: &'a [SubShape], tag: &str) -> Vec<&'a SubShape> {
    items
        .iter()
        .filter(|i| i.tags.iter().any(|t| t == tag))
        .collect()
}

fn block() -> OcctShape {
    K.make_box(20.0, 20.0, 10.0).unwrap()
}

#[test]
fn fillet_of_vertical_edges_matches_the_analytic_volume() {
    let b = block();
    let edges = vertical_edges(&b);
    assert_eq!(edges.len(), 4);
    let f = K.fillet(&b, &edges, 3.0, "round").expect("fillet");
    let m = K.metrics(&f).unwrap();
    assert!(m.valid);
    assert!(close(m.volume, 3640.0 + 90.0 * PI), "volume {}", m.volume);
    assert_eq!(m.faces, 10);
    assert_eq!(m.face_types.plane, 6);
    assert_eq!(m.face_types.cylinder, 4);
    assert_eq!(m.solids, 1);
}

#[test]
fn chamfer_of_vertical_edges_matches_the_analytic_volume() {
    let b = block();
    let edges = vertical_edges(&b);
    let c = K.chamfer(&b, &edges, 2.0, "bevel").expect("chamfer");
    let m = K.metrics(&c).unwrap();
    assert!(m.valid);
    assert!(close(m.volume, 3920.0), "volume {}", m.volume);
    assert_eq!(m.faces, 10);
    assert_eq!(m.face_types.plane, 10);
    let bevel = K.faces(&c).unwrap();
    let bevel = with_tag(&bevel, "bevel");
    assert_eq!(bevel.len(), 4, "chamfer faces carry the tag");
    for f in bevel {
        assert!(
            close(f.size, 20.0 * 2f64.sqrt()),
            "chamfer face area {}",
            f.size
        );
    }
}

#[test]
fn fillet_of_one_edge() {
    let b = K.make_box(10.0, 10.0, 10.0).unwrap();
    let edges = vertical_edges(&b);
    let f = K.fillet(&b, &edges[..1], 2.0, "").expect("fillet");
    let v = K.volume(&f).unwrap();
    assert!(close(v, 960.0 + 10.0 * PI), "volume {v}");
}

#[test]
fn fillet_faces_carry_the_tag_and_old_tags_survive() {
    let b = K.tagged(&block(), "base").unwrap();
    let edges = vertical_edges(&b);
    let f = K.fillet(&b, &edges, 3.0, "round").unwrap();
    let faces = K.faces(&f).unwrap();
    let round = with_tag(&faces, "round");
    assert_eq!(round.len(), 4, "fillet faces: {faces:?}");
    for r in &round {
        assert_eq!(r.kind, GeomKind::Cylinder);
        assert!(close(r.radius.unwrap(), 3.0));
        assert!(close(r.size, 15.0 * PI), "fillet face area {}", r.size);
    }
    for p in faces.iter().filter(|f| f.kind == GeomKind::Plane) {
        assert!(
            p.tags.iter().any(|t| t == "base"),
            "plane lost its tag: {p:?}"
        );
        assert!(
            !p.tags.iter().any(|t| t == "round"),
            "plane got the fillet tag: {p:?}"
        );
    }
    // The edges of the fillet faces carry the fillet tag too.
    let edges = K.edges(&f).unwrap();
    assert!(with_tag(&edges, "round").len() >= 8);
}

#[test]
fn duplicate_indices_are_one_edge() {
    let b = K.make_box(10.0, 10.0, 10.0).unwrap();
    let e = vertical_edges(&b)[0];
    let f = K.fillet(&b, &[e, e], 2.0, "").expect("fillet");
    let v = K.volume(&f).unwrap();
    assert!(close(v, 960.0 + 10.0 * PI), "volume {v}");
}

#[test]
fn too_large_fillet_is_an_error_and_keeps_the_input() {
    let b = K.make_box(10.0, 10.0, 10.0).unwrap();
    let all: Vec<usize> = (0..K.edges(&b).unwrap().len()).collect();
    let e = K
        .fillet(&b, &all, 6.0, "round")
        .err()
        .expect("radius 6 on a cube of 10 cannot be built");
    assert!(e.op.contains("fillet"), "op: {}", e.op);
    assert!(e.op.contains('6'), "op names the radius: {}", e.op);
    assert!(
        e.message.to_lowercase().contains("radius"),
        "message suggests a radius change: {}",
        e.message
    );
    // The input is unchanged.
    assert!(close(K.volume(&b).unwrap(), 1000.0));
}

#[test]
fn too_large_chamfer_is_an_error() {
    let b = K.make_box(10.0, 10.0, 10.0).unwrap();
    let e = vertical_edges(&b);
    let r = K.chamfer(&b, &e[..1], 11.0, "");
    assert!(r.is_err(), "chamfer 11 on a cube of 10 cannot be built");
    assert!(r.err().unwrap().op.contains("chamfer"));
}

#[test]
fn invalid_arguments_are_errors() {
    let b = K.make_box(10.0, 10.0, 10.0).unwrap();
    let e = vertical_edges(&b);

    let none = K.fillet(&b, &[], 1.0, "").err().expect("no edges");
    assert!(none.message.contains("edge"), "{none}");

    let out = K
        .fillet(&b, &[99], 1.0, "")
        .err()
        .expect("index out of range");
    assert!(out.message.contains("99"), "{out}");
    assert!(out.message.contains("12"), "names the edge count: {out}");

    for r in [0.0, -1.0, f64::NAN, f64::INFINITY] {
        let bad = K.fillet(&b, &e, r, "").err();
        assert!(bad.is_some(), "fillet radius {r} accepted");
        let bad = K.chamfer(&b, &e, r, "").err();
        assert!(bad.is_some(), "chamfer distance {r} accepted");
    }
    assert!(K.chamfer(&b, &[], 1.0, "").is_err());
    assert!(K.chamfer(&b, &[12], 1.0, "").is_err());
}

// Review check: a too-large fillet is not blamed on tiny sizes.
#[test]
fn too_large_fillet_message_does_not_blame_small_sizes() {
    let b = K.make_box(10.0, 10.0, 10.0).unwrap();
    let all: Vec<usize> = (0..K.edges(&b).unwrap().len()).collect();
    let e = K.fillet(&b, &all, 6.0, "").err().unwrap();
    assert!(!e.message.contains("too small"), "{e}");
}
