//! Flange r=12 h=4 on z=0, coaxial hub r=6 from z=4 to z=20, through bore r=3.

use cad_kernel::{Kernel, KernelError};

pub fn build<K: Kernel>(k: &K) -> Result<K::Shape, KernelError> {
    let flange = k.make_cylinder(12.0, 4.0)?;
    let hub = k.translate(&k.make_cylinder(6.0, 16.0)?, [0.0, 0.0, 4.0])?;
    let bore = k.make_cylinder(3.0, 20.0)?;
    k.difference(&k.union(&flange, &hub)?, &bore)
}
