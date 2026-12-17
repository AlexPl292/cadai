//! 40 x 20 x 5 plate, corner at the origin, two through holes r=3 at (10,10) and (30,10).

use cad_kernel::{Kernel, KernelError};

pub fn build<K: Kernel>(k: &K) -> Result<K::Shape, KernelError> {
    let plate = k.make_box(40.0, 20.0, 5.0)?;
    let hole = k.make_cylinder(3.0, 5.0)?;
    let plate = k.difference(&plate, &k.translate(&hole, [10.0, 10.0, 0.0])?)?;
    k.difference(&plate, &k.translate(&hole, [30.0, 10.0, 0.0])?)
}
