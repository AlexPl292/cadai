//! T065 acceptance checks (kernel part): how the faces meet along each edge.
//!
//! Provenance (analytic topology):
//! - A box has 12 edges, each between two perpendicular planes: all sharp.
//! - A cylinder has 3 edges: 2 circles between the side and a cap (90°), and the seam line
//!   that closes the periodic side face.
//! - A box 20 × 20 × 10 with its 4 vertical edges filleted r = 3: each quarter-cylinder face
//!   meets its two planar neighbours tangent along a vertical line (8 smooth edges). Its
//!   top and bottom arcs meet the caps at 90° (sharp).

use cad_kernel::{EdgeJoin, Kernel, OcctKernel};

const K: OcctKernel = OcctKernel;

fn count(joins: &[EdgeJoin], j: EdgeJoin) -> usize {
    joins.iter().filter(|&&x| x == j).count()
}

#[test]
fn box_edges_are_all_sharp() {
    let b = K.make_box(20.0, 20.0, 10.0).unwrap();
    let joins = K.edge_joins(&b).unwrap();
    assert_eq!(joins.len(), K.edges(&b).unwrap().len());
    assert_eq!(count(&joins, EdgeJoin::Sharp), 12, "{joins:?}");
}

#[test]
fn cylinder_has_one_seam_and_two_sharp_circles() {
    let c = K.make_cylinder(5.0, 10.0).unwrap();
    let edges = K.edges(&c).unwrap();
    let joins = K.edge_joins(&c).unwrap();
    assert_eq!(joins.len(), edges.len());
    assert_eq!(count(&joins, EdgeJoin::Seam), 1, "{joins:?}");
    assert_eq!(count(&joins, EdgeJoin::Sharp), 2, "{joins:?}");
    let seam = joins.iter().position(|&j| j == EdgeJoin::Seam).unwrap();
    assert!(edges[seam].direction.is_some(), "the seam is the line edge");
}

#[test]
fn tangent_fillet_borders_are_smooth() {
    let b = K.make_box(20.0, 20.0, 10.0).unwrap();
    let vertical: Vec<usize> = K
        .edges(&b)
        .unwrap()
        .iter()
        .enumerate()
        .filter(|(_, e)| e.direction.is_some_and(|d| d[2].abs() > 1.0 - 1e-9))
        .map(|(i, _)| i)
        .collect();
    let f = K.fillet(&b, &vertical, 3.0, "round").unwrap();
    let edges = K.edges(&f).unwrap();
    let joins = K.edge_joins(&f).unwrap();
    assert_eq!(joins.len(), edges.len());
    assert_eq!(count(&joins, EdgeJoin::Smooth), 8, "{joins:?}");
    for (e, j) in edges.iter().zip(&joins) {
        let vertical_line = e.direction.is_some_and(|d| d[2].abs() > 1.0 - 1e-9);
        assert_eq!(
            *j == EdgeJoin::Smooth,
            vertical_line,
            "edge at {:?}: {j:?}",
            e.center
        );
    }
}
