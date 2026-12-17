//! Registry of part models. Each model lives next to its oracle script and expected values.

use crate::ModelFn;

#[path = "../parts/flanged_bushing/model.rs"]
mod flanged_bushing;
#[path = "../parts/plate_with_holes/model.rs"]
mod plate_with_holes;
#[path = "../parts/rounded_block/model.rs"]
mod rounded_block;

pub(crate) const MODELS: &[(&str, ModelFn)] = &[
    ("flanged_bushing", flanged_bushing::build),
    ("plate_with_holes", plate_with_holes::build),
    ("rounded_block", rounded_block::build),
];
