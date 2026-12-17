//! Cube 20 centered at the origin, intersected with a sphere r=13 at the origin,
//! then rotated 30 degrees about the Z axis.

use cad_kernel::{Kernel, KernelError};

pub fn build<K: Kernel>(k: &K) -> Result<K::Shape, KernelError> {
    let cube = k.translate(&k.make_box(20.0, 20.0, 20.0)?, [-10.0, -10.0, -10.0])?;
    let block = k.intersection(&cube, &k.make_sphere(13.0)?)?;
    k.rotate(&block, [0.0, 0.0, 0.0], [0.0, 0.0, 1.0], 30.0)
}
