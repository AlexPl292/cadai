//! Checker of the `speaker-wall-mount` benchmark task: measures the six STL outputs and
//! compares them with the task's `reference.json`. Reads only STL files and the reference,
//! never cadai internals.
//!
//! Rules (tolerance `t` = `tolerance_rel` of the reference):
//! - valid: closed, consistently wound, one connected component, positive volume.
//! - volume: |V − V_ref| ≤ t·V_ref per variant (shell, skeleton, full).
//! - bbox (shell and full; the prompt gives no skeleton envelope): x is shifted by the peg
//!   centre (measured: footprint centre; reference: midpoint of `bbox_A.x`), so the prompt
//!   placement (x = 0) and the reference placement (x = −40) both pass. Each coordinate within
//!   t × the reference span of its axis. B expects the A box mirrored in x.
//! - orientation: the largest tilted plane is the top face. Its normal per component within
//!   t·|n_ref| (B: x negated), its angle to the wall within t, and its height at the peg centre
//!   (x = footprint centre, y = 0) within t of `pz`.

use std::collections::{BTreeMap, HashMap};
use std::fs;
use std::path::Path;

use serde_json::{json, Value};

/// Benchmark task name.
pub const TASK: &str = "speaker-wall-mount";

/// Geometry of one STL mesh.
#[derive(Debug, Clone)]
pub struct MeshMeasurement {
    /// Closed, consistently wound, one connected component, positive volume.
    pub valid: bool,
    /// Why the mesh is not a valid closed solid.
    pub problems: Vec<String>,
    /// Signed volume in mm³ (negative for inward winding).
    pub volume: f64,
    pub bbox_min: [f64; 3],
    pub bbox_max: [f64; 3],
    /// Centre x of the footprint (vertices at the minimum z).
    pub footprint_x: f64,
    /// Unit outward normal of the largest tilted plane, if any.
    pub top_normal: Option<[f64; 3]>,
    /// `top_normal · p` for points p on that plane.
    pub top_offset: Option<f64>,
}

type V3 = [f64; 3];

fn sub(a: V3, b: V3) -> V3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn cross(a: V3, b: V3) -> V3 {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

fn dot(a: V3, b: V3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn norm(a: V3) -> f64 {
    dot(a, a).sqrt()
}

fn unit(a: V3) -> V3 {
    let l = norm(a);
    [a[0] / l, a[1] / l, a[2] / l]
}

const STL_SHAPE: &str =
    "expected a binary STL (80-byte header, triangle count, 50 bytes per triangle) or an ASCII STL starting with `solid`";

/// Triangles of a binary or ASCII STL, in f32 as stored.
fn parse_stl(bytes: &[u8]) -> Result<Vec<[[f32; 3]; 3]>, String> {
    if bytes.len() >= 84 {
        let n = u32::from_le_bytes([bytes[80], bytes[81], bytes[82], bytes[83]]) as usize;
        if n.checked_mul(50).and_then(|b| b.checked_add(84)) == Some(bytes.len()) {
            let f = |at: usize| {
                f32::from_le_bytes([bytes[at], bytes[at + 1], bytes[at + 2], bytes[at + 3]])
            };
            return Ok((0..n)
                .map(|i| {
                    let base = 84 + 50 * i + 12;
                    [0, 1, 2].map(|v| [0, 1, 2].map(|c| f(base + 12 * v + 4 * c)))
                })
                .collect());
        }
    }
    let text = std::str::from_utf8(bytes).map_err(|_| STL_SHAPE.to_owned())?;
    if !text.trim_start().starts_with("solid") {
        return Err(STL_SHAPE.into());
    }
    let mut points = Vec::new();
    for (index, line) in text.lines().enumerate() {
        let mut words = line.split_whitespace();
        if words.next() != Some("vertex") {
            continue;
        }
        let coords: Vec<f32> = words.filter_map(|w| w.parse().ok()).collect();
        if coords.len() != 3 {
            return Err(format!(
                "line {}: expected `vertex x y z`, got {:?}",
                index + 1,
                line.trim()
            ));
        }
        points.push([coords[0], coords[1], coords[2]]);
    }
    if points.len() % 3 != 0 {
        return Err(format!("{} vertices, expected 3 per facet", points.len()));
    }
    Ok(points.chunks(3).map(|c| [c[0], c[1], c[2]]).collect())
}

fn find(parent: &mut [usize], mut i: usize) -> usize {
    while parent[i] != i {
        parent[i] = parent[parent[i]];
        i = parent[i];
    }
    i
}

/// Largest tilted plane: (unit normal, offset).
fn top_plane(points: &[V3], tris: &[[usize; 3]]) -> Option<(V3, f64)> {
    let faces: Vec<(V3, f64, V3)> = tris
        .iter()
        .filter_map(|t| {
            let [a, b, c] = t.map(|i| points[i]);
            let n = cross(sub(b, a), sub(c, a));
            let area2 = norm(n);
            (area2 > 0.0).then(|| {
                let centroid = [0, 1, 2].map(|k| (a[k] + b[k] + c[k]) / 3.0);
                (unit(n), area2 / 2.0, centroid)
            })
        })
        .filter(|(n, _, _)| n[2] > 0.05 && n[2] < 0.995)
        .collect();
    // Normal buckets on a 0.001 grid; the largest area wins.
    let mut buckets: BTreeMap<[i64; 3], (f64, V3)> = BTreeMap::new();
    for (n, area, _) in &faces {
        let key = n.map(|c| (c * 1000.0).round() as i64);
        let entry = buckets.entry(key).or_insert((0.0, [0.0; 3]));
        entry.0 += area;
        entry.1 = [0, 1, 2].map(|k| entry.1[k] + n[k] * area);
    }
    let (_, (_, sum)) = buckets
        .into_iter()
        .max_by(|a, b| a.1 .0.total_cmp(&b.1 .0))?;
    let rep = unit(sum);
    // Triangles within 0.5° of it, binned by plane offset (0.05 mm); the largest bin and its
    // neighbours form the top face.
    let cos = 0.5f64.to_radians().cos();
    let mut bins: BTreeMap<i64, (f64, V3, f64)> = BTreeMap::new();
    for (n, area, centroid) in &faces {
        if dot(*n, rep) < cos {
            continue;
        }
        let d = dot(rep, *centroid);
        let entry = bins
            .entry((d / 0.05).round() as i64)
            .or_insert((0.0, [0.0; 3], 0.0));
        entry.0 += area;
        entry.1 = [0, 1, 2].map(|k| entry.1[k] + n[k] * area);
        entry.2 += d * area;
    }
    // Ordered maps: on equal area `max_by` takes the last key, so the outermost plane wins.
    let (&best, _) = bins.iter().max_by(|a, b| a.1 .0.total_cmp(&b.1 .0))?;
    let (mut area, mut sum, mut offset) = (0.0, [0.0; 3], 0.0);
    for k in best - 1..=best + 1 {
        if let Some((a, n, d)) = bins.get(&k) {
            area += a;
            sum = [0, 1, 2].map(|i| sum[i] + n[i]);
            offset += d;
        }
    }
    Some((unit(sum), offset / area))
}

/// Measures an STL file (binary or ASCII).
pub fn measure_stl(path: &Path) -> Result<MeshMeasurement, String> {
    let name = path.file_name().map_or_else(
        || path.display().to_string(),
        |n| n.to_string_lossy().into(),
    );
    let bytes = fs::read(path).map_err(|e| format!("{name}: cannot read ({e})"))?;
    let raw = parse_stl(&bytes).map_err(|e| format!("{name}: {e}"))?;

    // Weld vertices by exact stored value; −0 and +0 are one vertex.
    let mut index: HashMap<[u32; 3], usize> = HashMap::new();
    let mut points: Vec<V3> = Vec::new();
    let mut tris: Vec<[usize; 3]> = Vec::new();
    for t in &raw {
        let ids = t.map(|p| {
            let p = p.map(|c| c + 0.0);
            *index.entry(p.map(f32::to_bits)).or_insert_with(|| {
                points.push(p.map(f64::from));
                points.len() - 1
            })
        });
        if ids[0] != ids[1] && ids[1] != ids[2] && ids[0] != ids[2] {
            tris.push(ids);
        }
    }
    if tris.is_empty() {
        return Err(format!("{name}: no triangles"));
    }

    let mut problems = Vec::new();
    let mut edges: HashMap<(usize, usize), u32> = HashMap::new();
    for t in &tris {
        for k in 0..3 {
            *edges.entry((t[k], t[(k + 1) % 3])).or_default() += 1;
        }
    }
    let open = edges
        .iter()
        .filter(|(&(a, b), &n)| n != 1 || edges.get(&(b, a)) != Some(&1))
        .count();
    if open > 0 {
        problems.push(format!(
            "not closed: {open} edges lack exactly one opposite edge (holes, non-manifold edges or flipped triangles)"
        ));
    }

    let mut parent: Vec<usize> = (0..points.len()).collect();
    for t in &tris {
        for k in 1..3 {
            let (a, b) = (find(&mut parent, t[0]), find(&mut parent, t[k]));
            parent[a] = b;
        }
    }
    let mut roots: Vec<usize> = tris.iter().map(|t| find(&mut parent, t[0])).collect();
    roots.sort_unstable();
    roots.dedup();
    if roots.len() > 1 {
        problems.push(format!(
            "{} solids (separate shells), expected 1",
            roots.len()
        ));
    }

    let volume: f64 = tris
        .iter()
        .map(|t| dot(points[t[0]], cross(points[t[1]], points[t[2]])) / 6.0)
        .sum();
    if volume <= 0.0 {
        problems.push(format!(
            "inward-facing triangles: signed volume {volume:.3} mm³ is not positive"
        ));
    }

    let mut bbox_min = [f64::INFINITY; 3];
    let mut bbox_max = [f64::NEG_INFINITY; 3];
    for t in &tris {
        for &i in t {
            for k in 0..3 {
                bbox_min[k] = bbox_min[k].min(points[i][k]);
                bbox_max[k] = bbox_max[k].max(points[i][k]);
            }
        }
    }
    let (mut fx0, mut fx1) = (f64::INFINITY, f64::NEG_INFINITY);
    for t in &tris {
        for &i in t {
            if points[i][2] <= bbox_min[2] + 1e-3 {
                fx0 = fx0.min(points[i][0]);
                fx1 = fx1.max(points[i][0]);
            }
        }
    }
    let top = top_plane(&points, &tris);
    Ok(MeshMeasurement {
        valid: problems.is_empty(),
        problems,
        volume,
        bbox_min,
        bbox_max,
        footprint_x: (fx0 + fx1) / 2.0,
        top_normal: top.map(|t| t.0),
        top_offset: top.map(|t| t.1),
    })
}

/// Score of the whole task: all six outputs.
#[derive(Debug, Clone)]
pub struct MountScore {
    /// Every output is a valid closed solid.
    pub valid: bool,
    /// Every output volume matches its variant.
    pub volume: bool,
    /// Shell and full bounding boxes match (peg-centred, B mirrored).
    pub bbox: bool,
    /// pz, normal and face angle match for every output.
    pub orientation: bool,
    /// Per-output measurements and errors.
    pub outputs: Vec<Value>,
}

impl MountScore {
    pub fn passed(&self) -> bool {
        self.valid && self.volume && self.bbox && self.orientation
    }

    pub fn to_json(&self) -> Value {
        json!({
            "valid": self.valid, "volume": self.volume, "bbox": self.bbox,
            "orientation": self.orientation, "outputs": self.outputs,
        })
    }
}

/// The reference values the checker uses.
struct Reference {
    tol: f64,
    pz: f64,
    normal_a: V3,
    angle: f64,
    /// bbox_A with x shifted by the reference peg centre: [axis][min, max].
    bbox_a: [[f64; 2]; 3],
    volume_cm3: HashMap<&'static str, f64>,
    outputs: Vec<(String, &'static str, char)>,
}

fn reference(path: &Path) -> Result<Reference, String> {
    let name = path.display();
    let bytes = fs::read(path).map_err(|e| format!("{name}: cannot read ({e})"))?;
    let r: Value = serde_json::from_slice(&bytes).map_err(|e| format!("{name}: {e}"))?;
    let num = |v: &Value, field: &str| {
        v.as_f64()
            .filter(|x| x.is_finite())
            .ok_or_else(|| format!("{name}: expected a number at {field}"))
    };
    let outputs = r["outputs"]
        .as_array()
        .ok_or_else(|| format!("{name}: expected an `outputs` array of STL file names"))?
        .iter()
        .map(|o| {
            let file = o
                .as_str()
                .ok_or_else(|| format!("{name}: expected strings in `outputs`"))?;
            let parts: Vec<&str> = file.split('_').collect();
            let variant = match parts.get(1) {
                Some(&"Shell") => "shell",
                Some(&"Skel") => "skeleton",
                Some(&"Full") => "full",
                _ => "",
            };
            let side = match parts.get(2) {
                Some(&"A") => 'A',
                Some(&"B") => 'B',
                _ => '?',
            };
            if variant.is_empty()
                || side == '?'
                || !file.ends_with(".stl")
                || file.contains(['/', '\\'])
            {
                return Err(format!(
                    "{name}: outputs: cannot read variant and side of {file:?}; expected Mount_<Shell|Skel|Full>_<A|B>_<tag>.stl"
                ));
            }
            Ok((file.to_owned(), variant, side))
        })
        .collect::<Result<Vec<_>, String>>()?;
    let c = &r["checks"];
    let normal = c["normal_A"]
        .as_array()
        .filter(|a| a.len() == 3)
        .ok_or_else(|| format!("{name}: expected checks.normal_A as [x, y, z]"))?;
    let normal_a = [0, 1, 2]
        .map(|i| num(&normal[i], "checks.normal_A"))
        .into_iter()
        .collect::<Result<Vec<_>, _>>()?;
    let mut bbox_a = [[0.0; 2]; 3];
    for (k, axis) in ["x", "y", "z"].iter().enumerate() {
        let field = format!("checks.bbox_A.{axis}");
        let pair = c["bbox_A"][axis]
            .as_array()
            .filter(|a| a.len() == 2)
            .ok_or_else(|| format!("{name}: expected {field} as [min, max]"))?;
        bbox_a[k] = [num(&pair[0], &field)?, num(&pair[1], &field)?];
    }
    let peg_x = (bbox_a[0][0] + bbox_a[0][1]) / 2.0;
    bbox_a[0] = bbox_a[0].map(|x| x - peg_x);
    let mut volume_cm3 = HashMap::new();
    for variant in ["shell", "skeleton", "full"] {
        let field = format!("checks.volume_cm3.{variant}");
        volume_cm3.insert(variant, num(&c["volume_cm3"][variant], &field)?);
    }
    Ok(Reference {
        tol: num(&r["tolerance_rel"], "tolerance_rel")?,
        pz: num(&c["pz"], "checks.pz")?,
        normal_a: [normal_a[0], normal_a[1], normal_a[2]],
        angle: num(
            &c["face_angle_to_wall_deg"],
            "checks.face_angle_to_wall_deg",
        )?,
        bbox_a,
        volume_cm3,
        outputs,
    })
}

/// STL file names the task asks for, in reference order.
pub fn outputs(reference_path: &Path) -> Result<Vec<String>, String> {
    Ok(reference(reference_path)?
        .outputs
        .into_iter()
        .map(|o| o.0)
        .collect())
}

/// Checks the outputs named in `reference` inside `dir`. `Err` only for an unusable reference.
pub fn check(reference_path: &Path, dir: &Path) -> Result<MountScore, String> {
    let r = reference(reference_path)?;
    let within = |got: f64, want: f64| (got - want).abs() <= r.tol * want.abs();
    let mut score = MountScore {
        valid: true,
        volume: true,
        bbox: true,
        orientation: true,
        outputs: Vec::new(),
    };
    for (file, variant, side) in &r.outputs {
        let mut entry = json!({"file": file, "variant": variant, "side": side.to_string()});
        let checks_bbox = *variant != "skeleton";
        let m = match measure_stl(&dir.join(file)) {
            Ok(m) => m,
            Err(e) => {
                entry["valid"] = json!(false);
                entry["error"] = json!(e);
                score.valid = false;
                score.volume = false;
                score.bbox &= !checks_bbox;
                score.orientation = false;
                score.outputs.push(entry);
                continue;
            }
        };
        let mut errors = m.problems.clone();
        let volume_cm3 = m.volume / 1000.0;
        let volume_ok = within(volume_cm3, r.volume_cm3[variant]);

        let sign = if *side == 'B' { -1.0 } else { 1.0 };
        let want_normal = [sign * r.normal_a[0], r.normal_a[1], r.normal_a[2]];
        let mut want_box = r.bbox_a;
        if *side == 'B' {
            want_box[0] = [-r.bbox_a[0][1], -r.bbox_a[0][0]];
        }
        let got_box = [0, 1, 2].map(|k| {
            let shift = if k == 0 { m.footprint_x } else { 0.0 };
            [m.bbox_min[k] - shift, m.bbox_max[k] - shift]
        });
        let bbox_ok = (0..3).all(|k| {
            let span = want_box[k][1] - want_box[k][0];
            (0..2).all(|j| (got_box[k][j] - want_box[k][j]).abs() <= r.tol * span)
        });

        let (pz, angle, orientation_ok) = match (m.top_normal, m.top_offset) {
            (Some(n), Some(d)) => {
                let pz = (d - n[0] * m.footprint_x) / n[2];
                let angle = n[2].clamp(-1.0, 1.0).acos().to_degrees();
                let normal_ok = (0..3).all(|k| within(n[k], want_normal[k]));
                let ok = normal_ok && within(pz, r.pz) && within(angle, r.angle);
                (json!(pz), json!(angle), ok)
            }
            _ => {
                errors.push("no tilted planar face (expected the top face of the wedge)".into());
                (Value::Null, Value::Null, false)
            }
        };

        entry["valid"] = json!(m.valid);
        entry["error"] = if errors.is_empty() {
            Value::Null
        } else {
            json!(format!("{file}: {}", errors.join("; ")))
        };
        entry["volume_cm3"] = json!(volume_cm3);
        entry["bbox"] = json!({"min": m.bbox_min, "max": m.bbox_max, "peg_x": m.footprint_x});
        entry["normal"] = json!(m.top_normal);
        entry["pz"] = pz;
        entry["face_angle_deg"] = angle;
        entry["checks"] = json!({
            "volume": volume_ok,
            "bbox": if checks_bbox { json!(bbox_ok) } else { Value::Null },
            "orientation": orientation_ok,
        });
        score.valid &= m.valid;
        score.volume &= volume_ok;
        score.bbox &= !checks_bbox || bbox_ok;
        score.orientation &= orientation_ok;
        score.outputs.push(entry);
    }
    Ok(score)
}
