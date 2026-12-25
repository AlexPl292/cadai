//! T265 acceptance checks (kernel part): a failed fillet reports OCCT's faulty contours.
//!
//! Reproducer: a block 48 × 22 × 51 with a boss Ø26 × 16 on its top, every edge but the
//! boss top circle rounded with R2.
//!
//! Provenance of the expected contours: OCP `BRepFilletAPI_MakeFillet` (oracle venv) on
//! cadai's STEP export of the part (`cad export`), every edge with a bounding-box minimum
//! z below 66.9 added with R2: `IsDone() = False`, `NbContours() = 20`,
//! `NbFaultyContours() = 4`, each `ChFiDS_StartsolFailure` with one edge, whose midpoints
//! (`BRepAdaptor_Curve` at the middle parameter) are the lines (0, -11, 51) and (0, 11, 51)
//! and the circle arcs (0, -13, 51) and (0, 13, 51).

use cad_kernel::{FilletFaultStatus, GeomKind, Kernel, OcctKernel, OcctShape, SubShape};

const K: OcctKernel = OcctKernel;

fn part() -> OcctShape {
    let body = K.make_box(48.0, 22.0, 51.0).unwrap();
    let body = K.translate(&body, [-24.0, -11.0, 0.0]).unwrap();
    let boss = K.make_cylinder(13.0, 16.0).unwrap();
    let boss = K.translate(&boss, [0.0, 0.0, 51.0]).unwrap();
    K.union(&body, &boss).unwrap()
}

/// Whether `p` lies in the bounding box of `e`, within 1e-6.
fn in_bbox(e: &SubShape, p: [f64; 3]) -> bool {
    (0..3).all(|c| p[c] >= e.bbox.min[c] - 1e-6 && p[c] <= e.bbox.max[c] + 1e-6)
}

#[test]
fn a_failed_fillet_names_occts_faulty_contours() {
    let p = part();
    let edges = K.edges(&p).unwrap();
    let picked: Vec<usize> = (0..edges.len())
        .filter(|&i| edges[i].bbox.min[2] < 66.9)
        .collect();
    let Err(e) = K.fillet(&p, &picked, 2.0, "") else {
        panic!("R2 on all edges fails");
    };
    let faults = e.fillet_faults();
    assert_eq!(faults.len(), 4, "{faults:?} of {e}");
    let mut found = Vec::new();
    for f in &faults {
        assert_eq!(f.status, FilletFaultStatus::NoStartingSolution, "{f:?}");
        assert_eq!(f.edges.len(), 1, "{f:?}");
        let edge = &edges[f.edges[0]];
        assert!(picked.contains(&f.edges[0]), "{f:?}");
        assert!(
            (edge.bbox.min[2] - 51.0).abs() < 1e-6 && (edge.bbox.max[2] - 51.0).abs() < 1e-6,
            "{edge:?}"
        );
        found.push((edge.kind, edge.clone()));
    }
    for (kind, mid) in [
        (GeomKind::Line, [0.0, -11.0, 51.0]),
        (GeomKind::Line, [0.0, 11.0, 51.0]),
        (GeomKind::Circle, [0.0, -13.0, 51.0]),
        (GeomKind::Circle, [0.0, 13.0, 51.0]),
    ] {
        let hits = found
            .iter()
            .filter(|(k, e)| *k == kind && in_bbox(e, mid))
            .count();
        assert_eq!(hits, 1, "{kind:?} through {mid:?} in {faults:?}");
    }
    assert!(e.message.contains("no starting solution"), "{e}");
}

#[test]
fn a_fillet_that_works_or_fails_otherwise_has_no_faults() {
    // Bad radius: refused before OCCT.
    let p = part();
    let Err(e) = K.fillet(&p, &[0], -1.0, "") else {
        panic!("negative radius");
    };
    assert!(e.fillet_faults().is_empty(), "{e}");
}

/// Review check: the raw edge indices of the faulty-contour list never show in the error
/// text (`Display`), which an LLM reads; `fillet_faults` still reads them.
#[test]
fn the_error_text_hides_the_raw_contour_indices() {
    let p = part();
    let edges = K.edges(&p).unwrap();
    let picked: Vec<usize> = (0..edges.len())
        .filter(|&i| edges[i].bbox.min[2] < 66.9)
        .collect();
    let Err(e) = K.fillet(&p, &picked, 2.0, "") else {
        panic!("R2 on all edges fails");
    };
    assert_eq!(e.fillet_faults().len(), 4, "{e:?}");
    let text = e.to_string();
    assert!(!text.contains("[edges "), "{text}");
    assert!(!text.contains("failing contours"), "{text}");
}
