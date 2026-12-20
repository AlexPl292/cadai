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
/// missing parent directory, an empty list or a mesh that is not closed is an error.
pub fn write_3mf(meshes: &[Mesh], path: &Path) -> Result<(), KernelError> {
    let op = format!("write_3mf({})", path.display());
    writable_path(&op, path)?;
    if meshes.is_empty() {
        return Err(KernelError {
            op,
            message: "no meshes; there is nothing to write. Mesh a solid part.".into(),
        });
    }
    for m in meshes {
        non_empty(&op, m)?;
    }

    let mut model = String::from(concat!(
        r#"<?xml version="1.0" encoding="UTF-8"?>"#,
        "\n",
        r#"<model unit="millimeter" xml:lang="en-US" "#,
        r#"xmlns="http://schemas.microsoft.com/3dmanufacturing/core/2015/02">"#,
        "\n",
        r#"<metadata name="Application">cadai</metadata>"#,
        "\n<resources>\n"
    ));
    for (i, m) in meshes.iter().enumerate() {
        let (points, triangles) = weld(m);
        if let Some(edge) = open_edge(&triangles) {
            return Err(KernelError {
                op,
                message: format!(
                    "body {} of {} is not a closed surface: the mesh edge between points {:?} \
                     and {:?} has no opposite edge. 3MF needs closed solids. Export a part \
                     made of solids, or use .stl for an open surface.",
                    i + 1,
                    meshes.len(),
                    points[edge.0 as usize],
                    points[edge.1 as usize]
                ),
            });
        }
        model.push_str(&format!(
            "<object id=\"{}\" type=\"model\">\n<mesh>\n<vertices>\n",
            i + 1
        ));
        for p in points {
            model.push_str(&format!(
                "<vertex x=\"{}\" y=\"{}\" z=\"{}\"/>\n",
                p[0], p[1], p[2]
            ));
        }
        model.push_str("</vertices>\n<triangles>\n");
        for t in triangles {
            model.push_str(&format!(
                "<triangle v1=\"{}\" v2=\"{}\" v3=\"{}\"/>\n",
                t[0], t[1], t[2]
            ));
        }
        model.push_str("</triangles>\n</mesh>\n</object>\n");
    }
    model.push_str("</resources>\n<build>\n");
    for i in 0..meshes.len() {
        model.push_str(&format!("<item objectid=\"{}\"/>\n", i + 1));
    }
    model.push_str("</build>\n</model>\n");

    const CONTENT_TYPES: &str = concat!(
        r#"<?xml version="1.0" encoding="UTF-8"?>"#,
        "\n",
        r#"<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types">"#,
        r#"<Default Extension="rels" "#,
        r#"ContentType="application/vnd.openxmlformats-package.relationships+xml"/>"#,
        r#"<Default Extension="model" "#,
        r#"ContentType="application/vnd.ms-package.3dmanufacturing-3dmodel+xml"/>"#,
        "</Types>\n"
    );
    const RELS: &str = concat!(
        r#"<?xml version="1.0" encoding="UTF-8"?>"#,
        "\n",
        r#"<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">"#,
        r#"<Relationship Target="/3D/3dmodel.model" Id="rel0" "#,
        r#"Type="http://schemas.microsoft.com/3dmanufacturing/2013/01/3dmodel"/>"#,
        "</Relationships>\n"
    );
    let bytes = zip(
        &op,
        &[
            ("[Content_Types].xml", CONTENT_TYPES.as_bytes()),
            ("_rels/.rels", RELS.as_bytes()),
            ("3D/3dmodel.model", model.as_bytes()),
        ],
    )?;
    write_file(&op, path, &bytes)
}

/// Points of `mesh` with equal coordinates merged into one, and the triangles over the merged
/// points. Triangles that lose an area (two corners merged) are dropped.
fn weld(mesh: &Mesh) -> (Vec<[f64; 3]>, Vec<[u32; 3]>) {
    let mut index: std::collections::HashMap<[u64; 3], u32> = std::collections::HashMap::new();
    let mut points = Vec::new();
    let map: Vec<u32> = mesh
        .positions
        .iter()
        .map(|p| {
            // `+ 0.0` turns -0.0 into 0.0, so both get one key.
            let key = p.map(|c| (c + 0.0).to_bits());
            *index.entry(key).or_insert_with(|| {
                points.push(*p);
                (points.len() - 1) as u32
            })
        })
        .collect();
    let triangles = mesh
        .triangles
        .iter()
        .map(|t| t.map(|i| map[i as usize]))
        .filter(|t| t[0] != t[1] && t[1] != t[2] && t[2] != t[0])
        .collect();
    (points, triangles)
}

/// A directed edge of `triangles` that is used more than once or has no opposite edge, if any
/// (a closed oriented mesh uses each directed edge once and its reverse once).
fn open_edge(triangles: &[[u32; 3]]) -> Option<(u32, u32)> {
    let mut count: std::collections::HashMap<(u32, u32), u32> = std::collections::HashMap::new();
    for t in triangles {
        for e in [(t[0], t[1]), (t[1], t[2]), (t[2], t[0])] {
            *count.entry(e).or_default() += 1;
        }
    }
    count
        .iter()
        .find(|(&(a, b), &n)| n != 1 || count.get(&(b, a)) != Some(&1))
        .map(|(&e, _)| e)
}

/// ZIP archive (PKWARE APPNOTE) of `files`, each deflated.
fn zip(op: &str, files: &[(&str, &[u8])]) -> Result<Vec<u8>, KernelError> {
    use std::io::Write;
    let too_large = || KernelError {
        op: op.into(),
        message: "the 3MF model is larger than 4 GiB. Use a larger mesh tolerance.".into(),
    };
    let io_err = |e: std::io::Error| KernelError {
        op: op.into(),
        message: format!("compressing the 3MF package failed: {e}"),
    };
    // Version 2.0 (deflate), no flags, DOS date 1980-01-01 00:00.
    const VERSION: u16 = 20;
    const DEFLATE: u16 = 8;
    const DATE: u16 = (1 << 5) | 1;
    let mut out = Vec::new();
    let mut central = Vec::new();
    for (name, data) in files {
        let mut enc =
            flate2::write::DeflateEncoder::new(Vec::new(), flate2::Compression::default());
        enc.write_all(data).map_err(io_err)?;
        let packed = enc.finish().map_err(io_err)?;
        let crc = crc32fast::hash(data);
        let csize = u32::try_from(packed.len()).map_err(|_| too_large())?;
        let usize_ = u32::try_from(data.len()).map_err(|_| too_large())?;
        let offset = u32::try_from(out.len()).map_err(|_| too_large())?;
        let n = name.len() as u16;
        let common = |v: &mut Vec<u8>| {
            v.extend_from_slice(&VERSION.to_le_bytes());
            v.extend_from_slice(&0u16.to_le_bytes());
            v.extend_from_slice(&DEFLATE.to_le_bytes());
            v.extend_from_slice(&0u16.to_le_bytes());
            v.extend_from_slice(&DATE.to_le_bytes());
            v.extend_from_slice(&crc.to_le_bytes());
            v.extend_from_slice(&csize.to_le_bytes());
            v.extend_from_slice(&usize_.to_le_bytes());
            v.extend_from_slice(&n.to_le_bytes());
            v.extend_from_slice(&0u16.to_le_bytes());
        };
        out.extend_from_slice(&0x0403_4b50u32.to_le_bytes());
        common(&mut out);
        out.extend_from_slice(name.as_bytes());
        out.extend_from_slice(&packed);

        central.extend_from_slice(&0x0201_4b50u32.to_le_bytes());
        central.extend_from_slice(&VERSION.to_le_bytes());
        common(&mut central);
        // Comment length, disk number, internal and external attributes.
        central.extend_from_slice(&[0; 10]);
        central.extend_from_slice(&offset.to_le_bytes());
        central.extend_from_slice(name.as_bytes());
    }
    let cd_offset = u32::try_from(out.len()).map_err(|_| too_large())?;
    let cd_size = central.len() as u32;
    out.extend_from_slice(&central);
    let count = files.len() as u16;
    out.extend_from_slice(&0x0605_4b50u32.to_le_bytes());
    out.extend_from_slice(&[0; 4]);
    out.extend_from_slice(&count.to_le_bytes());
    out.extend_from_slice(&count.to_le_bytes());
    out.extend_from_slice(&cd_size.to_le_bytes());
    out.extend_from_slice(&cd_offset.to_le_bytes());
    out.extend_from_slice(&0u16.to_le_bytes());
    Ok(out)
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
