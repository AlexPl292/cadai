//! T007 acceptance checks (kernel part): face/edge descriptors and tags that follow the
//! kernel history through transforms and booleans.
//!
//! Provenance of expected values: analytic. Box faces: area = product of two sizes, centre =
//! face midpoint, outward normal ±axis. Cylinder r, h: lateral area 2πrh, cap area πr²,
//! edges = 2 circles of radius r + 1 seam line of length h (OCCT/build123d convention, see
//! T003 `cyl.py`). A hole cut with a cylinder has the same 3 edges and 1 cylindrical face.

use std::f64::consts::PI;

use cad_kernel::{GeomKind, Kernel, OcctKernel, OcctShape, SubShape};

const K: OcctKernel = OcctKernel;

fn close(a: f64, b: f64) -> bool {
    (a - b).abs() <= 1e-6 * b.abs().max(1.0)
}

fn close3(a: [f64; 3], b: [f64; 3]) -> bool {
    (0..3).all(|i| close(a[i], b[i]))
}

fn faces(s: &OcctShape) -> Vec<SubShape> {
    K.faces(s).expect("faces")
}

fn edges(s: &OcctShape) -> Vec<SubShape> {
    K.edges(s).expect("edges")
}

fn with_tag<'a>(items: &'a [SubShape], tag: &str) -> Vec<&'a SubShape> {
    items
        .iter()
        .filter(|i| i.tags.iter().any(|t| t == tag))
        .collect()
}

fn count_kind(items: &[&SubShape], kind: GeomKind) -> usize {
    items.iter().filter(|i| i.kind == kind).count()
}

/// Plate 40 × 20 × 5 tagged `plate` minus a vertical bore of radius `r` at (20, 10) from
/// z = `z0` up to z = 5, tagged `bore`.
fn plate_minus_bore(r: f64, z0: f64) -> OcctShape {
    let plate = K
        .tagged(&K.make_box(40.0, 20.0, 5.0).unwrap(), "plate")
        .unwrap();
    let bore = K
        .make_cylinder(r, 5.0 - z0)
        .and_then(|c| K.translate(&c, [20.0, 10.0, z0]))
        .unwrap();
    let bore = K.tagged(&bore, "bore").unwrap();
    K.difference(&plate, &bore).unwrap()
}

#[test]
fn box_faces_have_outward_normals_centers_and_areas() {
    let b = K.make_box(10.0, 20.0, 30.0).unwrap();
    let fs = faces(&b);
    assert_eq!(fs.len(), 6);
    // (normal, centre, area)
    let expected = [
        ([-1.0, 0.0, 0.0], [0.0, 10.0, 15.0], 600.0),
        ([1.0, 0.0, 0.0], [10.0, 10.0, 15.0], 600.0),
        ([0.0, -1.0, 0.0], [5.0, 0.0, 15.0], 300.0),
        ([0.0, 1.0, 0.0], [5.0, 20.0, 15.0], 300.0),
        ([0.0, 0.0, -1.0], [5.0, 10.0, 0.0], 200.0),
        ([0.0, 0.0, 1.0], [5.0, 10.0, 30.0], 200.0),
    ];
    for (n, c, a) in expected {
        let f = fs
            .iter()
            .find(|f| f.normal.is_some_and(|fnorm| close3(fnorm, n)))
            .unwrap_or_else(|| panic!("no face with outward normal {n:?}: {fs:?}"));
        assert_eq!(f.kind, GeomKind::Plane);
        assert!(close3(f.center, c), "face {n:?}: centre {:?}", f.center);
        assert!(close(f.size, a), "face {n:?}: area {}", f.size);
        assert!(f.tags.is_empty(), "untagged shape has tags: {:?}", f.tags);
    }
}

#[test]
fn box_edges_are_lines_with_lengths() {
    let b = K.make_box(10.0, 20.0, 30.0).unwrap();
    let es = edges(&b);
    assert_eq!(es.len(), 12);
    for (dir, len) in [
        ([1.0, 0.0, 0.0], 10.0),
        ([0.0, 1.0, 0.0], 20.0),
        ([0.0, 0.0, 1.0], 30.0),
    ] {
        let along: Vec<_> = es
            .iter()
            .filter(|e| {
                e.direction
                    .is_some_and(|d| close3(d, dir) || close3(d, [-dir[0], -dir[1], -dir[2]]))
            })
            .collect();
        assert_eq!(along.len(), 4, "edges along {dir:?}");
        for e in along {
            assert_eq!(e.kind, GeomKind::Line);
            assert!(close(e.size, len), "length {} along {dir:?}", e.size);
        }
    }
}

#[test]
fn cylinder_descriptors() {
    let (r, h) = (3.0, 7.0);
    let c = K.make_cylinder(r, h).unwrap();
    let fs = faces(&c);
    assert_eq!(fs.len(), 3);
    let side: Vec<_> = fs.iter().filter(|f| f.kind == GeomKind::Cylinder).collect();
    assert_eq!(side.len(), 1);
    assert!(close(side[0].radius.unwrap(), r));
    assert!(close(side[0].size, 2.0 * PI * r * h));
    let axis = side[0].axis.unwrap();
    assert!(close(axis[2].abs(), 1.0), "cylinder axis {axis:?}");
    let caps: Vec<_> = fs.iter().filter(|f| f.kind == GeomKind::Plane).collect();
    assert_eq!(caps.len(), 2);
    for cap in caps {
        assert!(close(cap.size, PI * r * r));
    }

    let es = edges(&c);
    assert_eq!(es.len(), 3);
    let circles: Vec<_> = es.iter().filter(|e| e.kind == GeomKind::Circle).collect();
    assert_eq!(circles.len(), 2);
    let mut zs: Vec<f64> = circles
        .iter()
        .map(|e| {
            assert!(close(e.radius.unwrap(), r));
            assert!(close(e.size, 2.0 * PI * r));
            e.center[2]
        })
        .collect();
    zs.sort_by(f64::total_cmp);
    assert!(
        close(zs[0], 0.0) && close(zs[1], h),
        "circle centres z {zs:?}"
    );
    let seam: Vec<_> = es.iter().filter(|e| e.kind == GeomKind::Line).collect();
    assert_eq!(seam.len(), 1);
    assert!(close(seam[0].size, h));
}

#[test]
fn sphere_has_no_degenerated_edges() {
    // Analytic: one spherical face of area 4πr²; the only real edge is the seam (half circle).
    let s = K.make_sphere(2.0).unwrap();
    let fs = faces(&s);
    assert_eq!(fs.len(), 1);
    assert_eq!(fs[0].kind, GeomKind::Sphere);
    assert!(close(fs[0].radius.unwrap(), 2.0));
    assert!(close(fs[0].size, 4.0 * PI * 4.0));
    let es = edges(&s);
    assert_eq!(es.len(), 1, "edges {es:?}");
    assert!(close(es[0].size, PI * 2.0));
}

#[test]
fn tagged_marks_every_face_and_edge() {
    let b = K
        .tagged(&K.make_box(1.0, 2.0, 3.0).unwrap(), "base")
        .unwrap();
    let b = K.tagged(&b, "also").unwrap();
    for item in faces(&b).iter().chain(edges(&b).iter()) {
        assert_eq!(item.tags, vec!["also".to_string(), "base".to_string()]);
    }
}

#[test]
fn tags_follow_translate_and_rotate() {
    let b = K
        .tagged(&K.make_box(1.0, 2.0, 3.0).unwrap(), "base")
        .unwrap();
    let moved = K.translate(&b, [10.0, 0.0, 0.0]).unwrap();
    let turned = K.rotate(&moved, [0.0; 3], [0.0, 0.0, 1.0], 90.0).unwrap();
    for s in [&moved, &turned] {
        let fs = faces(s);
        let es = edges(s);
        assert_eq!((fs.len(), es.len()), (6, 12));
        for item in fs.iter().chain(es.iter()) {
            assert_eq!(item.tags, vec!["base".to_string()]);
        }
    }
    // The top face moved with the shape: centre (10.5, 1, 3) after the move.
    let top = faces(&moved)
        .into_iter()
        .find(|f| f.normal.is_some_and(|n| close3(n, [0.0, 0.0, 1.0])))
        .unwrap();
    assert!(close3(top.center, [10.5, 1.0, 3.0]), "{:?}", top.center);
}

#[test]
fn through_hole_tags() {
    let r = 3.0;
    let s = plate_minus_bore(r, 0.0);
    let fs = faces(&s);
    let es = edges(&s);
    assert_eq!((fs.len(), es.len()), (7, 15));
    for item in fs.iter().chain(es.iter()) {
        assert!(!item.tags.is_empty(), "untagged item {item:?}");
    }
    assert_eq!(with_tag(&fs, "plate").len(), 6);
    let bore_faces = with_tag(&fs, "bore");
    assert_eq!(bore_faces.len(), 1, "{bore_faces:?}");
    assert_eq!(bore_faces[0].kind, GeomKind::Cylinder);
    assert!(close(bore_faces[0].radius.unwrap(), r));

    let bore_edges = with_tag(&es, "bore");
    assert_eq!(bore_edges.len(), 3, "{bore_edges:?}");
    assert_eq!(count_kind(&bore_edges, GeomKind::Circle), 2);
    assert_eq!(count_kind(&bore_edges, GeomKind::Line), 1);
    for e in bore_edges.iter().filter(|e| e.kind == GeomKind::Circle) {
        assert!(close(e.radius.unwrap(), r));
    }
    // The 12 box edges stay plate edges.
    assert_eq!(count_kind(&with_tag(&es, "plate"), GeomKind::Line), 12);
}

#[test]
fn blind_hole_tags() {
    // Hole from z = 2 to the top: cylindrical wall + flat bottom at z = 2. Material lies
    // below the bottom, so its outward normal is +Z.
    let s = plate_minus_bore(4.0, 2.0);
    let fs = faces(&s);
    let bore_faces = with_tag(&fs, "bore");
    assert_eq!(bore_faces.len(), 2, "{bore_faces:?}");
    let bottom = bore_faces
        .iter()
        .find(|f| f.kind == GeomKind::Plane)
        .expect("hole bottom");
    assert!(close3(bottom.normal.unwrap(), [0.0, 0.0, 1.0]));
    assert!(close3(bottom.center, [20.0, 10.0, 2.0]));
    assert!(close(bottom.size, PI * 16.0));

    let es = edges(&s);
    let bore_edges = with_tag(&es, "bore");
    assert_eq!(bore_edges.len(), 3, "{bore_edges:?}");
    let mut zs: Vec<f64> = bore_edges
        .iter()
        .filter(|e| e.kind == GeomKind::Circle)
        .map(|e| e.center[2])
        .collect();
    zs.sort_by(f64::total_cmp);
    assert_eq!(zs.len(), 2);
    assert!(close(zs[0], 2.0) && close(zs[1], 5.0), "{zs:?}");
}

#[test]
fn union_and_intersection_keep_both_tags() {
    let a = K
        .tagged(&K.make_box(10.0, 10.0, 10.0).unwrap(), "a")
        .unwrap();
    let b = K
        .make_box(10.0, 10.0, 10.0)
        .and_then(|b| K.translate(&b, [5.0, 5.0, 5.0]))
        .and_then(|b| K.tagged(&b, "b"))
        .unwrap();
    for s in [K.union(&a, &b).unwrap(), K.intersection(&a, &b).unwrap()] {
        let fs = faces(&s);
        assert_eq!(fs.len(), if with_tag(&fs, "a").len() == 3 { 6 } else { 12 });
        assert_eq!(with_tag(&fs, "a").len(), fs.len() / 2, "{fs:?}");
        assert_eq!(with_tag(&fs, "b").len(), fs.len() / 2, "{fs:?}");
        for e in edges(&s) {
            assert!(!e.tags.is_empty(), "untagged edge {e:?}");
        }
    }
}

#[test]
fn tags_survive_a_move_after_a_boolean() {
    let s = K
        .translate(&plate_minus_bore(2.0, 0.0), [0.0, 0.0, 100.0])
        .unwrap();
    let es = edges(&s);
    let bore_edges = with_tag(&es, "bore");
    assert_eq!(bore_edges.len(), 3);
    for e in bore_edges.iter().filter(|e| e.kind == GeomKind::Circle) {
        assert!(e.center[2] >= 100.0 - 1e-9, "{e:?}");
        assert!(close(e.radius.unwrap(), 2.0));
    }
}

#[test]
fn hole_circle_tags_do_not_depend_on_a_flush_cutter() {
    // Review check: a circle where the bore meets the plate lies on a plate face and a
    // bore face, so it is created by both, whether the cutter is flush (z 0..5) or
    // overshoots (z -1..6).
    let plate = K
        .tagged(&K.make_box(40.0, 20.0, 5.0).unwrap(), "plate")
        .unwrap();
    for (z0, h) in [(0.0, 5.0), (-1.0, 7.0)] {
        let bore = K
            .make_cylinder(3.0, h)
            .and_then(|c| K.translate(&c, [20.0, 10.0, z0]))
            .and_then(|c| K.tagged(&c, "bore"))
            .unwrap();
        let s = K.difference(&plate, &bore).unwrap();
        let circles: Vec<_> = edges(&s)
            .into_iter()
            .filter(|e| e.kind == GeomKind::Circle)
            .collect();
        assert_eq!(circles.len(), 2);
        for c in circles {
            assert_eq!(
                c.tags,
                vec!["bore".to_string(), "plate".to_string()],
                "cutter z0 = {z0}: {c:?}"
            );
        }
    }
}
