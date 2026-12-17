//! T019 acceptance checks (kernel part): `shell` with open faces given as indices into
//! `Kernel::faces`, inward thickness.
//!
//! Provenance of expected values: analytic. An inward shell of a box keeps the outer box and
//! removes the inner box that is `t` smaller on every closed side and reaches through every
//! open face.
//! - Box 40 × 30 × 20, top open, t = 2: inner 36 × 26 × 18, V = 24000 − 16848 = 7152.
//! - Same box, top and bottom open, t = 2: inner 36 × 26 × 20, V = 24000 − 18720 = 5280.
//! - Area, top open: outside 2·(40·30 + 40·20 + 30·20) − 40·30 = 4000, rim 40·30 − 36·26 =
//!   264, inside 36·26 + 2·(36·18 + 26·18) = 3168; A = 7432.

use cad_kernel::{Kernel, OcctKernel, OcctShape, SubShape};

const K: OcctKernel = OcctKernel;

fn close(a: f64, b: f64) -> bool {
    (a - b).abs() <= 1e-6 * b.abs().max(1.0)
}

fn cup_blank() -> OcctShape {
    K.make_box(40.0, 30.0, 20.0).unwrap()
}

/// Index of the planar face whose outward normal is `n`.
fn face_with_normal(s: &OcctShape, n: [f64; 3]) -> usize {
    K.faces(s)
        .unwrap()
        .iter()
        .position(|f| {
            f.normal
                .is_some_and(|m| (0..3).all(|i| (m[i] - n[i]).abs() < 1e-9))
        })
        .expect("face with that normal")
}

fn with_tag<'a>(items: &'a [SubShape], tag: &str) -> Vec<&'a SubShape> {
    items
        .iter()
        .filter(|i| i.tags.iter().any(|t| t == tag))
        .collect()
}

#[test]
fn shell_with_open_top_matches_the_analytic_volume_and_area() {
    let b = cup_blank();
    let top = face_with_normal(&b, [0.0, 0.0, 1.0]);
    let s = K.shell(&b, &[top], 2.0, "cup").expect("shell");
    let m = K.metrics(&s).unwrap();
    assert!(m.valid);
    assert_eq!(m.solids, 1);
    assert!(close(m.volume, 7152.0), "volume {}", m.volume);
    assert!(close(m.area, 7432.0), "area {}", m.area);
    for i in 0..3 {
        assert!(m.bbox.min[i].abs() < 1e-5, "bbox min {:?}", m.bbox.min);
        assert!(
            (m.bbox.max[i] - [40.0, 30.0, 20.0][i]).abs() < 1e-5,
            "bbox max {:?}",
            m.bbox.max
        );
    }
    // 5 outer walls, 5 inner walls, 1 rim face.
    assert_eq!(m.faces, 11);
}

#[test]
fn shell_with_two_open_faces_is_a_tube() {
    let b = cup_blank();
    let top = face_with_normal(&b, [0.0, 0.0, 1.0]);
    let bottom = face_with_normal(&b, [0.0, 0.0, -1.0]);
    let s = K.shell(&b, &[top, bottom], 2.0, "").expect("shell");
    let m = K.metrics(&s).unwrap();
    assert!(m.valid);
    assert!(close(m.volume, 5280.0), "volume {}", m.volume);
}

#[test]
fn shell_tags_the_inner_walls_and_keeps_the_outer_tags() {
    let b = K.tagged(&cup_blank(), "blank").unwrap();
    let top = face_with_normal(&b, [0.0, 0.0, 1.0]);
    let s = K.shell(&b, &[top], 2.0, "cup").expect("shell");
    let faces = K.faces(&s).unwrap();
    // Inner walls: 4 side walls and the floor at z = 2.
    let inner = with_tag(&faces, "cup");
    assert_eq!(inner.len(), 5, "faces tagged `cup`: {inner:?}");
    for f in &inner {
        let c = f.center;
        assert!(
            c[0] > 1.0 && c[0] < 39.0 && c[1] > 1.0 && c[1] < 29.0 && c[2] > 1.0,
            "a `cup` face is not an inner wall: {f:?}"
        );
    }
    // The outer bottom keeps the tag of the blank.
    assert!(faces
        .iter()
        .any(|f| f.center[2].abs() < 1e-9 && f.tags.iter().any(|t| t == "blank")));
    // Edges of the inner walls carry the tag too.
    let edges = K.edges(&s).unwrap();
    assert!(!with_tag(&edges, "cup").is_empty());
}

#[test]
fn shell_too_thick_is_an_error_naming_the_thickness() {
    let b = cup_blank();
    let top = face_with_normal(&b, [0.0, 0.0, 1.0]);
    // Inward 16 from both 30-wide sides leaves nothing.
    let e = K.shell(&b, &[top], 16.0, "").err().expect("an error");
    assert!(e.op.contains("shell"), "{e}");
    assert!(e.message.contains("thickness"), "{e}");
}

#[test]
fn shell_rejects_bad_thickness() {
    let b = cup_blank();
    let top = face_with_normal(&b, [0.0, 0.0, 1.0]);
    for t in [0.0, -2.0, f64::NAN, f64::INFINITY] {
        let e = K.shell(&b, &[top], t, "").err().expect("an error");
        assert!(e.message.contains("thickness"), "{t}: {e}");
    }
}

#[test]
fn shell_rejects_no_faces_and_bad_indices() {
    let b = cup_blank();
    let e = K.shell(&b, &[], 2.0, "").err().expect("an error");
    assert!(e.message.contains("face"), "{e}");
    let e = K.shell(&b, &[6], 2.0, "").err().expect("an error");
    assert!(e.message.contains("out of range"), "{e}");
}

/// Review: a failure on a tiny thickness must not blame a too large thickness.
#[test]
fn shell_failure_on_a_tiny_thickness_does_not_say_too_large() {
    let b = K.make_box(60.0, 40.0, 10.0).unwrap();
    let top = face_with_normal(&b, [0.0, 0.0, 1.0]);
    if let Err(e) = K.shell(&b, &[top], 1e-6, "") {
        assert!(!e.message.contains("too large"), "{e}");
    }
}
