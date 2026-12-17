//! Compact text observation of a part and of its change between two evaluations.

use cad_kernel::{Metrics, SubShape};

/// What an agent needs to know about one part after an evaluation.
#[derive(Debug, Clone, PartialEq)]
pub struct Snapshot {
    /// Name of the part (the variable that holds it).
    pub part: String,
    pub metrics: Metrics,
    /// Feature (statement) name and the number of faces it tagged, in program order.
    /// Features that tag no face are left out.
    pub features: Vec<(String, usize)>,
}

impl Snapshot {
    /// Snapshot of a part with `metrics` and `faces`. `order` lists the statement names in
    /// program order; it sets the order of the feature summary.
    pub fn new(part: &str, metrics: Metrics, faces: &[SubShape], order: &[String]) -> Self {
        let _ = (part, metrics, faces, order);
        todo!()
    }
}

/// Text observation of `next`. With `prev`, every changed number shows its previous value,
/// added and removed features are listed, and an unchanged part reads `no change`.
pub fn observe(prev: Option<&Snapshot>, next: &Snapshot) -> String {
    let _ = (prev, next);
    todo!()
}
