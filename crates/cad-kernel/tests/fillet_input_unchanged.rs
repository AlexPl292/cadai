//! T279 acceptance check (kernel part): a fillet does not change its input. The cause search
//! of a failed fillet leaves groups out and tries the rest again on the same part, and every
//! trial must see the part as the program made it; an earlier trial that left a raised
//! tolerance or another curve in a shared edge or vertex changes the outcome of the next one.
//!
//! Part: the T279 reproducer, a block 48 × 22 × 51 with a boss Ø26 × 16 on its top and a
//! step 20 × 22 × 3 cut from one end of its bottom. Trials: R2 on every edge but the boss
//! top circle (it fails: OCCT faulty contours at z = 51, see `fillet_faults.rs`), then R2 on
//! each of those edges alone (some work, some fail). The expected values are the part's own
//! values before the trials: the property is that nothing changes.

use cad_kernel::{Kernel, OcctKernel, OcctShape};

const K: OcctKernel = OcctKernel;

fn part() -> OcctShape {
    let body = K.make_box(48.0, 22.0, 51.0).unwrap();
    let body = K.translate(&body, [-24.0, -11.0, 0.0]).unwrap();
    let boss = K.make_cylinder(13.0, 16.0).unwrap();
    let boss = K.translate(&boss, [0.0, 0.0, 51.0]).unwrap();
    let step = K.make_box(20.0, 22.0, 3.0).unwrap();
    let step = K.translate(&step, [4.0, -11.0, 0.0]).unwrap();
    K.difference(&K.union(&body, &boss).unwrap(), &step)
        .unwrap()
}

/// The tolerance of the part and the bounding box of each of its edges.
fn state(p: &OcctShape) -> (f64, Vec<[f64; 6]>) {
    let edges = K.edges(p).unwrap();
    let boxes = edges
        .iter()
        .map(|e| {
            let (a, b) = (e.bbox.min, e.bbox.max);
            [a[0], a[1], a[2], b[0], b[1], b[2]]
        })
        .collect();
    (K.max_tolerance(p).unwrap(), boxes)
}

#[test]
fn fillet_trials_leave_their_input_as_it_was() {
    let p = part();
    // The diagnosis reads the edge joins before its trials.
    K.edge_joins(&p).unwrap();
    let before = state(&p);
    let edges = K.edges(&p).unwrap();
    let picked: Vec<usize> = (0..edges.len())
        .filter(|&i| edges[i].bbox.min[2] < 66.9)
        .collect();
    assert!(
        K.fillet(&p, &picked, 2.0, "").is_err(),
        "R2 on all edges fails"
    );
    assert_eq!(state(&p), before, "after the failed fillet of all edges");
    let mut worked = 0;
    for &i in &picked {
        if K.fillet(&p, &[i], 2.0, "").is_ok() {
            worked += 1;
        }
        assert_eq!(state(&p), before, "after the fillet of edge {i} alone");
    }
    assert!(worked > 0, "some edges work alone");
}
