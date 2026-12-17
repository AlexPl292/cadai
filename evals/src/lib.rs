//! Golden part evals: build each part in `evals/parts/<name>/` with cadai and compare its
//! metrics with `expected.json`, which the independent oracle (build123d) generates.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

use cad_kernel::{BBox, FaceTypeCounts, Kernel, KernelError, Metrics, OcctKernel, OcctShape};
use serde_json::Value;

mod parts;

/// Builds a part with the OCCT kernel.
pub type ModelFn = fn(&OcctKernel) -> Result<OcctShape, KernelError>;

/// Registered part models: (directory name under `evals/parts/`, builder).
pub fn models() -> &'static [(&'static str, ModelFn)] {
    parts::MODELS
}

/// Reference metrics as printed by `oracle/measure.py`.
#[derive(Debug, Clone, PartialEq)]
pub struct Expected {
    pub volume: f64,
    pub area: f64,
    pub bbox: BBox,
    pub face_count: usize,
    pub edge_count: usize,
    pub vertex_count: usize,
    pub is_valid: bool,
    /// build123d `GeomType` name (`PLANE`, `CYLINDER`, ...) → face count.
    pub face_types: BTreeMap<String, usize>,
}

impl Expected {
    /// Parses the JSON that `oracle/measure.py` prints.
    pub fn from_json(text: &str) -> Result<Expected, String> {
        let v: Value = serde_json::from_str(text).map_err(|e| {
            format!("not valid JSON ({e}); regenerate with scripts/regen-expected.sh")
        })?;
        let face_types = field(&v, "face_types")?
            .as_object()
            .ok_or("key `face_types` must be an object of counts")?
            .iter()
            .map(|(k, n)| {
                n.as_u64()
                    .map(|n| (k.clone(), n as usize))
                    .ok_or_else(|| format!("face_types.{k} must be a count, got {n}"))
            })
            .collect::<Result<_, _>>()?;
        Ok(Expected {
            volume: number(&v, "volume")?,
            area: number(&v, "area")?,
            bbox: BBox {
                min: point(&v, "min")?,
                max: point(&v, "max")?,
            },
            face_count: count(&v, "face_count")?,
            edge_count: count(&v, "edge_count")?,
            vertex_count: count(&v, "vertex_count")?,
            is_valid: field(&v, "is_valid")?
                .as_bool()
                .ok_or("key `is_valid` must be true or false")?,
            face_types,
        })
    }
}

fn field<'a>(v: &'a Value, key: &str) -> Result<&'a Value, String> {
    v.get(key)
        .ok_or_else(|| format!("missing key `{key}`; regenerate with scripts/regen-expected.sh"))
}

fn number(v: &Value, key: &str) -> Result<f64, String> {
    field(v, key)?
        .as_f64()
        .ok_or_else(|| format!("key `{key}` must be a number"))
}

fn count(v: &Value, key: &str) -> Result<usize, String> {
    field(v, key)?
        .as_u64()
        .map(|n| n as usize)
        .ok_or_else(|| format!("key `{key}` must be a non-negative integer"))
}

fn point(v: &Value, corner: &str) -> Result<[f64; 3], String> {
    let p = field(field(v, "bbox")?, corner)
        .map_err(|_| format!("missing key `bbox.{corner}`"))?
        .as_array()
        .filter(|a| a.len() == 3)
        .ok_or_else(|| format!("key `bbox.{corner}` must be [x, y, z]"))?;
    let mut out = [0.0; 3];
    for (i, c) in p.iter().enumerate() {
        out[i] = c
            .as_f64()
            .ok_or_else(|| format!("bbox.{corner}[{i}] must be a number"))?;
    }
    Ok(out)
}

/// Maps build123d `GeomType` names onto cadai's face type counters.
fn face_types_as_cadai(names: &BTreeMap<String, usize>) -> FaceTypeCounts {
    let mut c = FaceTypeCounts::default();
    for (name, &n) in names {
        match name.as_str() {
            "PLANE" => c.plane += n,
            "CYLINDER" => c.cylinder += n,
            "CONE" => c.cone += n,
            "SPHERE" => c.sphere += n,
            "TORUS" => c.torus += n,
            "BEZIER" | "BSPLINE" => c.spline += n,
            _ => c.other += n,
        }
    }
    c
}

fn face_types_text(c: &FaceTypeCounts) -> String {
    let all = [
        ("PLANE", c.plane),
        ("CYLINDER", c.cylinder),
        ("CONE", c.cone),
        ("SPHERE", c.sphere),
        ("TORUS", c.torus),
        ("SPLINE", c.spline),
        ("OTHER", c.other),
    ];
    let parts: Vec<String> = all
        .iter()
        .filter(|(_, n)| *n > 0)
        .map(|(k, n)| format!("{k}={n}"))
        .collect();
    format!("{{{}}}", parts.join(" "))
}

/// Allowed deviation per metric. Counts, face types and validity must match exactly.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Tolerances {
    /// Relative tolerance for volume.
    pub volume_rel: f64,
    /// Relative tolerance for surface area.
    pub area_rel: f64,
    /// Absolute tolerance for each bounding-box coordinate, in model units (mm).
    pub bbox_abs: f64,
}

/// Tolerances the suite uses for every part.
pub const TOLERANCES: Tolerances = Tolerances {
    volume_rel: 1e-6,
    area_rel: 1e-6,
    bbox_abs: 1e-5,
};

/// Every metric where `got` deviates from `expected` beyond `tol`, one message each.
/// An empty list means the part matches.
pub fn compare(got: &Metrics, expected: &Expected, tol: &Tolerances) -> Vec<String> {
    let mut out = Vec::new();
    if got.valid != expected.is_valid {
        out.push(format!(
            "is_valid: got {}, expected {}",
            got.valid, expected.is_valid
        ));
    }
    for (name, g, e, rel) in [
        ("volume", got.volume, expected.volume, tol.volume_rel),
        ("area", got.area, expected.area, tol.area_rel),
    ] {
        let err = (g - e).abs() / e.abs();
        if err.is_nan() || err > rel {
            out.push(format!(
                "{name}: got {g}, expected {e} (relative error {err:.1e} > {rel:.0e})"
            ));
        }
    }
    for (corner, g, e) in [
        ("min", got.bbox.min, expected.bbox.min),
        ("max", got.bbox.max, expected.bbox.max),
    ] {
        for i in 0..3 {
            let err = (g[i] - e[i]).abs();
            if err.is_nan() || err > tol.bbox_abs {
                out.push(format!(
                    "bbox.{corner}[{i}]: got {}, expected {} (error {err:.1e} > {:.0e})",
                    g[i], e[i], tol.bbox_abs
                ));
            }
        }
    }
    for (name, g, e) in [
        ("face_count", got.faces, expected.face_count),
        ("edge_count", got.edges, expected.edge_count),
        ("vertex_count", got.vertices, expected.vertex_count),
    ] {
        if g != e {
            out.push(format!("{name}: got {g}, expected {e}"));
        }
    }
    let want = face_types_as_cadai(&expected.face_types);
    if got.face_types != want {
        out.push(format!(
            "face_types: got {}, expected {}",
            face_types_text(&got.face_types),
            face_types_text(&want)
        ));
    }
    out
}

/// Result of one part: `Ok` with its metrics, or `Err` with one message per problem.
pub type PartOutcome = Result<Metrics, Vec<String>>;

/// Report for one part: a single line when it passes; on failure a `FAIL` line followed by
/// one indented line per problem.
pub fn report_line(name: &str, outcome: &PartOutcome) -> String {
    match outcome {
        Ok(m) => format!(
            "ok   {name:<20} V={:.6} A={:.6} F={} E={} V#={}\n",
            m.volume, m.area, m.faces, m.edges, m.vertices
        ),
        Err(problems) => {
            let mut s = format!("FAIL {name}\n");
            for p in problems {
                s.push_str(&format!("     {p}\n"));
            }
            s
        }
    }
}

/// Outcome of a suite run.
#[derive(Debug, Clone, PartialEq)]
pub struct SuiteReport {
    /// (part name, outcome), sorted by name.
    pub parts: Vec<(String, PartOutcome)>,
}

impl SuiteReport {
    /// `true` if at least one part ran and every part passed.
    pub fn ok(&self) -> bool {
        !self.parts.is_empty() && self.parts.iter().all(|(_, o)| o.is_ok())
    }

    /// Compact text: one `report_line` per part and a summary line.
    pub fn render(&self) -> String {
        let mut s: String = self
            .parts
            .iter()
            .map(|(name, outcome)| report_line(name, outcome))
            .collect();
        let passed = self.parts.iter().filter(|(_, o)| o.is_ok()).count();
        let total = self.parts.len();
        if total == 0 {
            s.push_str("evals: no parts found; add a part directory under evals/parts/\n");
        } else {
            s.push_str(&format!("evals: {passed}/{total} ok\n"));
        }
        s
    }
}

/// Runs every part directory under `root` with the matching model from `models`.
/// A directory without a model, a model without a directory, or a missing `model.rs`,
/// `oracle.py` or `expected.json` is a failed part.
pub fn run_suite(root: &Path, models: &[(&'static str, ModelFn)]) -> SuiteReport {
    let mut names: BTreeSet<String> = models.iter().map(|(n, _)| n.to_string()).collect();
    let mut dirs = BTreeSet::new();
    if let Ok(entries) = fs::read_dir(root) {
        for e in entries.flatten() {
            if e.path().is_dir() {
                let name = e.file_name().to_string_lossy().into_owned();
                names.insert(name.clone());
                dirs.insert(name);
            }
        }
    }
    let parts = names
        .into_iter()
        .map(|name| {
            let model = models.iter().find(|(n, _)| *n == name).map(|(_, f)| *f);
            let outcome = run_part(&root.join(&name), dirs.contains(&name), model);
            (name, outcome)
        })
        .collect();
    SuiteReport { parts }
}

fn run_part(dir: &Path, dir_exists: bool, model: Option<ModelFn>) -> PartOutcome {
    if !dir_exists {
        return Err(vec![format!(
            "no part directory {}; add model.rs, oracle.py and expected.json there, \
             or remove the model from evals/src/parts.rs",
            dir.display()
        )]);
    }
    let mut problems: Vec<String> = ["model.rs", "oracle.py", "expected.json"]
        .iter()
        .filter(|f| !dir.join(f).is_file())
        .map(|f| {
            let hint = match *f {
                "expected.json" => "generate it with scripts/regen-expected.sh",
                "oracle.py" => "write the part in build123d and bind it to `result`",
                _ => "write the cadai model with `pub fn build<K: Kernel>`",
            };
            format!("missing {f} in {}; {hint}", dir.display())
        })
        .collect();
    let Some(model) = model else {
        problems.push("no model registered in evals/src/parts.rs for this directory".into());
        return Err(problems);
    };
    if !problems.is_empty() {
        return Err(problems);
    }
    let expected = fs::read_to_string(dir.join("expected.json"))
        .map_err(|e| e.to_string())
        .and_then(|t| Expected::from_json(&t))
        .map_err(|e| vec![format!("expected.json: {e}")])?;
    let kernel = OcctKernel;
    let shape = model(&kernel).map_err(|e| vec![format!("model: {e}")])?;
    let metrics = kernel
        .metrics(&shape)
        .map_err(|e| vec![format!("metrics: {e}")])?;
    let problems = compare(&metrics, &expected, &TOLERANCES);
    if problems.is_empty() {
        Ok(metrics)
    } else {
        Err(problems)
    }
}
