//! Mesh file writers: binary STL, glTF 2.0 binary (GLB) and 3MF.

use std::path::Path;

use crate::{writable_path, KernelError, Mesh};

/// Writes `mesh` as binary STL (model units, usually mm). A missing parent directory is an
/// error.
pub fn write_stl(mesh: &Mesh, path: &Path) -> Result<(), KernelError> {
    let op = format!("write_stl({})", path.display());
    writable_path(&op, path)?;
    non_empty(&op, mesh)?;
    let n = u32::try_from(mesh.triangles.len()).map_err(|_| KernelError {
        op: op.clone(),
        message: "the mesh has more than 2^32 triangles. Use a larger mesh tolerance.".into(),
    })?;
    let mut out = Vec::with_capacity(84 + 50 * mesh.triangles.len());
    let mut header = [b' '; 80];
    let title = b"cadai binary STL, units mm";
    header[..title.len()].copy_from_slice(title);
    out.extend_from_slice(&header);
    out.extend_from_slice(&n.to_le_bytes());
    for t in &mesh.triangles {
        let [a, b, c] = t.map(|i| mesh.positions[i as usize]);
        for v in unit_normal(a, b, c).iter().chain(&a).chain(&b).chain(&c) {
            out.extend_from_slice(&(*v as f32).to_le_bytes());
        }
        out.extend_from_slice(&0u16.to_le_bytes());
    }
    write_file(&op, path, &out)
}

/// Writes `meshes` as a 3MF package (3MF core spec 1.3): one object per mesh, units mm. Equal
/// points of a mesh become one vertex, so the mesh of a closed solid is a closed object. A
/// missing parent directory or an empty list is an error.
pub fn write_3mf(_meshes: &[Mesh], _path: &Path) -> Result<(), KernelError> {
    todo!("T161 write_3mf")
}

/// Writes `mesh` as GLB: one mesh with one primitive (positions and indices). Positions stay
/// in model millimetres with Z up; the node matrix scales them to metres and turns Z up into
/// the glTF Y up. A missing parent directory is an error.
pub fn write_glb(mesh: &Mesh, path: &Path) -> Result<(), KernelError> {
    let op = format!("write_glb({})", path.display());
    writable_path(&op, path)?;
    non_empty(&op, mesh)?;

    let mut bin = Vec::with_capacity(12 * mesh.positions.len() + 12 * mesh.triangles.len());
    let mut min = [f32::INFINITY; 3];
    let mut max = [f32::NEG_INFINITY; 3];
    for p in &mesh.positions {
        for i in 0..3 {
            let v = p[i] as f32;
            min[i] = min[i].min(v);
            max[i] = max[i].max(v);
            bin.extend_from_slice(&v.to_le_bytes());
        }
    }
    let positions_len = bin.len();
    for i in mesh.triangles.iter().flatten() {
        bin.extend_from_slice(&i.to_le_bytes());
    }
    let indices_len = bin.len() - positions_len;
    pad(&mut bin, 0);

    let vec3 = |v: [f32; 3]| format!("[{},{},{}]", v[0], v[1], v[2]);
    // Column-major: x → 0.001·x, y → −0.001·z, z → 0.001·y (Z up in mm to Y up in m).
    let matrix = "[0.001,0,0,0,0,0,-0.001,0,0,0.001,0,0,0,0,0,1]";
    let json = format!(
        concat!(
            r#"{{"asset":{{"version":"2.0","generator":"cadai"}},"scene":0,"#,
            r#""scenes":[{{"nodes":[0]}}],"nodes":[{{"mesh":0,"matrix":{matrix}}}],"#,
            r#""meshes":[{{"primitives":[{{"attributes":{{"POSITION":0}},"indices":1,"mode":4}}]}}],"#,
            r#""accessors":["#,
            r#"{{"bufferView":0,"componentType":5126,"count":{np},"type":"VEC3","min":{min},"max":{max}}},"#,
            r#"{{"bufferView":1,"componentType":5125,"count":{ni},"type":"SCALAR"}}],"#,
            r#""bufferViews":["#,
            r#"{{"buffer":0,"byteOffset":0,"byteLength":{pl},"target":34962}},"#,
            r#"{{"buffer":0,"byteOffset":{pl},"byteLength":{il},"target":34963}}],"#,
            r#""buffers":[{{"byteLength":{bl}}}]}}"#
        ),
        matrix = matrix,
        np = mesh.positions.len(),
        min = vec3(min),
        max = vec3(max),
        ni = 3 * mesh.triangles.len(),
        pl = positions_len,
        il = indices_len,
        bl = bin.len(),
    );
    let mut json = json.into_bytes();
    pad(&mut json, b' ');

    let total = 12 + 8 + json.len() + 8 + bin.len();
    let total = u32::try_from(total).map_err(|_| KernelError {
        op: op.clone(),
        message: "the GLB would exceed 4 GiB. Use a larger mesh tolerance.".into(),
    })?;
    let mut out = Vec::with_capacity(total as usize);
    out.extend_from_slice(b"glTF");
    out.extend_from_slice(&2u32.to_le_bytes());
    out.extend_from_slice(&total.to_le_bytes());
    out.extend_from_slice(&(json.len() as u32).to_le_bytes());
    out.extend_from_slice(&0x4E4F_534Au32.to_le_bytes()); // "JSON"
    out.extend_from_slice(&json);
    out.extend_from_slice(&(bin.len() as u32).to_le_bytes());
    out.extend_from_slice(&0x004E_4942u32.to_le_bytes()); // "BIN\0"
    out.extend_from_slice(&bin);
    write_file(&op, path, &out)
}

fn non_empty(op: &str, mesh: &Mesh) -> Result<(), KernelError> {
    if mesh.triangles.is_empty() {
        return Err(KernelError {
            op: op.into(),
            message: "the mesh has no triangles; there is nothing to write. Mesh a solid part."
                .into(),
        });
    }
    if let Some(t) = mesh
        .triangles
        .iter()
        .find(|t| t.iter().any(|&i| i as usize >= mesh.positions.len()))
    {
        return Err(KernelError {
            op: op.into(),
            message: format!(
                "triangle {t:?} refers to a point beyond the {} mesh points.",
                mesh.positions.len()
            ),
        });
    }
    Ok(())
}

/// Pads `buf` to a multiple of 4 bytes (GLB chunk alignment).
fn pad(buf: &mut Vec<u8>, byte: u8) {
    while !buf.len().is_multiple_of(4) {
        buf.push(byte);
    }
}

fn unit_normal(a: [f64; 3], b: [f64; 3], c: [f64; 3]) -> [f64; 3] {
    let u = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
    let v = [c[0] - a[0], c[1] - a[1], c[2] - a[2]];
    let n = [
        u[1] * v[2] - u[2] * v[1],
        u[2] * v[0] - u[0] * v[2],
        u[0] * v[1] - u[1] * v[0],
    ];
    let len = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt();
    if len > 0.0 {
        n.map(|x| x / len)
    } else {
        [0.0; 3]
    }
}

pub(crate) fn write_file(op: &str, path: &Path, bytes: &[u8]) -> Result<(), KernelError> {
    std::fs::write(path, bytes).map_err(|e| KernelError {
        op: op.into(),
        message: format!(
            "writing {} failed: {e}. Check that the path is writable.",
            path.display()
        ),
    })
}
