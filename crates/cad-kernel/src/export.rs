//! Mesh file writers: binary STL and glTF 2.0 binary (GLB).

use std::path::Path;

use crate::{KernelError, Mesh};

/// Writes `mesh` as binary STL (model units, usually mm). A missing parent directory is an
/// error.
pub fn write_stl(_mesh: &Mesh, _path: &Path) -> Result<(), KernelError> {
    todo!("T023")
}

/// Writes `mesh` as GLB: one mesh with one primitive (positions and indices). Positions stay
/// in model millimetres with Z up; the node matrix scales them to metres and turns Z up into
/// the glTF Y up. A missing parent directory is an error.
pub fn write_glb(_mesh: &Mesh, _path: &Path) -> Result<(), KernelError> {
    todo!("T023")
}
