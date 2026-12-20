//! Golden part evals: evaluate each `evals/parts/<name>/model.cad` with cadai and compare its
//! metrics with `expected.json`, which the independent oracle (build123d) generates.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

use cad_kernel::{BBox, FaceTypeCounts, Kernel, Metrics, OcctKernel};
use serde_json::Value;

pub mod advantage;
pub mod bench;
pub mod mania_inputs;
pub mod speaker_mount;
pub mod trace;
pub mod usage;

/// Publish trusted host reports after checking the complete corpus sequence.
pub fn publish_reports(root: &Path, dir: &Path, date: &str, rows: &[Value]) -> Result<(), String> {
    publish_reports_for(root, &Backend::PAIR, dir, date, rows)
}

/// `publish_reports` for the sessions of `backends` (`benchmark_jobs_for`).
pub fn publish_reports_for(
    root: &Path,
    backends: &[Backend],
    dir: &Path,
    date: &str,
    rows: &[Value],
) -> Result<(), String> {
    use std::io::Write;
    if date.is_empty() || date.contains(['/', '\\']) {
        return Err("supply a date without path separators".into());
    }
    let jobs = benchmark_jobs_for(root, backends)?;
    if rows.len() != jobs.len() {
        return Err(format!(
            "expected {} reports, got {}",
            jobs.len(),
            rows.len()
        ));
    }
    for (i, (job, row)) in jobs.iter().zip(rows).enumerate() {
        let backend = job.backend.name();
        if row["task"] != job.task || row["backend"] != backend {
            return Err(format!(
                "report {}: expected {} ({backend})",
                i + 1,
                job.task
            ));
        }
    }
    let path = dir.join(format!("{date}.json"));
    let bytes = serde_json::to_vec(rows).map_err(|e| format!("serialize reports: {e}"))?;
    fs::create_dir_all(dir)
        .and_then(|_| fs::File::create_new(&path))
        .and_then(|mut file| file.write_all(&bytes))
        .map_err(|e| format!("publish {}: {e}", path.display()))
}

/// Score a trusted benchmark_jobs entry on the host, outside the agent workspace.
pub fn session_report(
    root: &Path,
    job: &Job,
    events: &str,
    valid: bool,
    actual: &SolidMeasurement,
) -> Result<Value, String> {
    let backend = job.backend.name();
    let context = |error: String| format!("{} ({backend}): {error}", job.task);
    let usage = usage::codex_usage(events).map_err(context)?;
    let path = root.join(&job.task).join("reference.json");
    let reference = load_reference(&path).map_err(context)?;
    let score = score_solid(valid, actual, &reference).map_err(context)?;
    Ok(serde_json::json!({
        "task": job.task, "backend": backend,
        "valid": score.valid, "volume": score.volume,
        "bbox": score.bbox, "face_types": score.face_types,
        "turns": usage.turns, "input_tokens": usage.input, "output_tokens": usage.output,
    }))
}

#[derive(Debug, PartialEq, Clone, Copy)]
pub enum Backend {
    Cadai,
    Build123d,
    /// build123d with the text-to-cad agent plugin and its `cad` command.
    TextToCad,
}

impl Backend {
    /// The default bench pair.
    pub const PAIR: [Backend; 2] = [Backend::Cadai, Backend::Build123d];

    pub fn name(&self) -> &'static str {
        match self {
            Self::Cadai => "cadai",
            Self::Build123d => "build123d",
            Self::TextToCad => "text-to-cad",
        }
    }

    /// Parses a `--backends` list: comma-separated names, cadai first (every report compares
    /// cadai with another backend), no name twice.
    pub fn parse_list(list: &str) -> Result<Vec<Backend>, String> {
        let all = [Self::Cadai, Self::Build123d, Self::TextToCad];
        let mut backends = Vec::new();
        for name in list.split(',') {
            let backend = all
                .into_iter()
                .find(|b| b.name() == name.trim())
                .ok_or_else(|| {
                    format!(
                        "--backends: unknown backend {name:?}; use cadai, build123d or text-to-cad"
                    )
                })?;
            if backends.contains(&backend) {
                return Err(format!("--backends: {name} is listed twice"));
            }
            backends.push(backend);
        }
        if backends.first() != Some(&Self::Cadai) || backends.len() < 2 {
            return Err(format!(
                "--backends {list:?}: list cadai first and at least one other backend, e.g. cadai,build123d"
            ));
        }
        Ok(backends)
    }
}

#[derive(Debug)]
pub struct Job {
    pub task: String,
    pub backend: Backend,
    pub prompt: String,
}

/// Prepare paired sessions (cadai, build123d) from a trusted corpus. Only prompt goes to the
/// agent.
pub fn benchmark_jobs(root: &Path) -> Result<Vec<Job>, String> {
    benchmark_jobs_for(root, &Backend::PAIR)
}

/// One session per task and backend, tasks in corpus order, backends in `backends` order.
pub fn benchmark_jobs_for(root: &Path, backends: &[Backend]) -> Result<Vec<Job>, String> {
    let read =
        |path: &Path| fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()));
    let path = root.join("order.txt");
    let order = read(&path)?;
    let mut seen = BTreeSet::new();
    let mut jobs = Vec::new();
    for (i, name) in order.lines().enumerate() {
        if name.is_empty()
            || !name
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_'))
            || !seen.insert(name)
        {
            return Err(format!("{}:{}: expected a unique task name using letters, digits, underscores or hyphens, got {name:?}", path.display(), i+1));
        }
        let source = root.join(name).join("prompt.md");
        let prompt = read(&source)?;
        if prompt.trim().is_empty() {
            return Err(format!("{}: expected nonblank prompt", source.display()));
        }
        for &backend in backends {
            jobs.push(Job {
                task: name.to_owned(),
                backend,
                prompt: prompt.clone(),
            });
        }
    }
    if jobs.is_empty() {
        return Err(format!("{}: expected at least one task", path.display()));
    }
    Ok(jobs)
}

/// Read a trusted benchmark reference, following at most one oracle link.
pub fn load_reference(path: &Path) -> Result<SolidMeasurement, String> {
    fn read(path: &Path) -> Result<Value, String> {
        let bytes = fs::read(path).map_err(|e| format!("{}: {e}", path.display()))?;
        serde_json::from_slice(&bytes).map_err(|e| format!("{}: {e}", path.display()))
    }
    let mut data = read(path)?;
    let mut source = path.to_owned();
    if let Some(link) = data.get("oracle") {
        let relative = link
            .as_str()
            .ok_or_else(|| format!("{}: expected oracle path", path.display()))?;
        source.set_file_name(relative);
        data = read(&source)?;
    }
    let error = |field: &str| format!("{}: invalid or missing {field}", source.display());
    let axis = |key: &str| {
        serde_json::from_value(data["bbox"][key].clone()).map_err(|_| error(&format!("bbox.{key}")))
    };
    let volume = data["volume"]
        .as_f64()
        .filter(|v| *v > 0.0)
        .ok_or_else(|| error("volume"))?;
    let bbox = BBox {
        min: axis("min")?,
        max: axis("max")?,
    };
    if (0..3).any(|i| bbox.min[i] >= bbox.max[i]) {
        return Err(error("bbox"));
    }
    Ok(SolidMeasurement {
        volume,
        bbox,
        face_types: serde_json::from_value(data["face_types"].clone())
            .map_err(|_| error("face_types"))?,
    })
}

/// The parts of a multi-part task reference (`"parts": [{"name", "oracle"}]`), in reference
/// order, each measurement read through its oracle link. `None` for a single-part reference.
/// A part name is the stem of the model file the agent saves (`box` → `box.cad`).
#[allow(clippy::type_complexity)]
pub fn load_parts(path: &Path) -> Result<Option<Vec<(String, SolidMeasurement)>>, String> {
    let bytes = fs::read(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let data: Value =
        serde_json::from_slice(&bytes).map_err(|e| format!("{}: {e}", path.display()))?;
    let Some(list) = data.get("parts") else {
        return Ok(None);
    };
    let error = |what: String| format!("{}: {what}", path.display());
    let list = list
        .as_array()
        .filter(|l| !l.is_empty())
        .ok_or_else(|| error("expected `parts` as a nonempty list of {name, oracle}".into()))?;
    let mut parts: Vec<(String, SolidMeasurement)> = Vec::new();
    for (i, part) in list.iter().enumerate() {
        let name = part["name"]
            .as_str()
            .ok_or_else(|| error(format!("parts[{i}]: expected a string `name`")))?;
        if name.is_empty()
            || !name
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_'))
        {
            return Err(error(format!(
                "parts[{i}]: expected a name of letters, digits, underscores or hyphens, got {name:?}"
            )));
        }
        if parts.iter().any(|(n, _)| n == name) {
            return Err(error(format!("parts[{i}]: duplicate part name {name:?}")));
        }
        let oracle = part["oracle"]
            .as_str()
            .ok_or_else(|| error(format!("parts[{i}] {name:?}: expected an `oracle` path")))?;
        let measured = load_reference(&path.with_file_name(oracle))?;
        parts.push((name.to_owned(), measured));
    }
    Ok(Some(parts))
}

#[derive(Clone)]
pub struct SolidMeasurement {
    pub volume: f64,
    pub bbox: BBox,
    pub face_types: BTreeMap<String, usize>,
}

#[derive(Debug, PartialEq)]
pub struct SolidScore {
    pub valid: bool,
    pub volume: bool,
    pub bbox: bool,
    pub face_types: bool,
}

/// Compare mm-based measurements. The caller checks single-solid validity.
pub fn score_solid(
    valid: bool,
    actual: &SolidMeasurement,
    reference: &SolidMeasurement,
) -> Result<SolidScore, String> {
    let mut bbox = true;
    for (source, m) in [("actual", actual), ("reference", reference)] {
        if !m.volume.is_finite() || m.volume <= 0.0 {
            return Err(format!("{source}: supply a finite positive volume"));
        }
        for axis in 0..3 {
            let lo = m.bbox.min[axis];
            let hi = m.bbox.max[axis];
            if !lo.is_finite() || !hi.is_finite() || lo > hi {
                return Err(format!(
                    "{source} bbox axis {axis}: supply finite min <= max"
                ));
            }
        }
    }
    for axis in 0..3 {
        for (value, target) in [
            (actual.bbox.min[axis], reference.bbox.min[axis]),
            (actual.bbox.max[axis], reference.bbox.max[axis]),
        ] {
            bbox &= (target - 1e-5..=target + 1e-5).contains(&value);
        }
    }
    let v = reference.volume;
    Ok(SolidScore {
        valid,
        volume: ((-1e-6_f64).mul_add(v, v)..=1e-6_f64.mul_add(v, v)).contains(&actual.volume),
        bbox,
        face_types: actual.face_types == reference.face_types,
    })
}

/// Score a single-part benchmark result against the task reference at `path`
/// (`reference.json`). Face types compare after `face_types_as_cadai` normalization; they pass
/// when they equal the oracle's, or any `accepted` map in the file that the optional
/// `face_types_any` link (relative to `path`) names.
pub fn score_reference(
    valid: bool,
    actual: &SolidMeasurement,
    path: &Path,
) -> Result<SolidScore, String> {
    let reference = load_reference(path)?;
    let accepted = accepted_face_types(path)?;
    let actual = normalized(actual);
    let mut score = score_solid(valid, &actual, &normalized(&reference))?;
    score.face_types |= accepted.into_iter().any(|face_types| {
        let alternative = SolidMeasurement {
            face_types,
            ..reference.clone()
        };
        normalized(&alternative).face_types == actual.face_types
    });
    Ok(score)
}

/// The `accepted` face-type maps of the file that reference.json's `face_types_any` names;
/// empty without that key.
fn accepted_face_types(path: &Path) -> Result<Vec<BTreeMap<String, usize>>, String> {
    let read = |path: &Path| -> Result<Value, String> {
        let bytes = fs::read(path).map_err(|e| format!("{}: {e}", path.display()))?;
        serde_json::from_slice(&bytes).map_err(|e| format!("{}: {e}", path.display()))
    };
    let Some(link) = read(path)?.get("face_types_any").cloned() else {
        return Ok(Vec::new());
    };
    let relative = link.as_str().ok_or_else(|| {
        format!(
            "{}: expected `face_types_any` as a path to a file of accepted face types",
            path.display()
        )
    })?;
    let source = path.with_file_name(relative);
    let data = read(&source)?;
    let error = |what: String| {
        format!(
            "{}: {what}; expected {{\"accepted\": [{{\"face_types\": {{TYPE: count}}}}]}}",
            source.display()
        )
    };
    let list = data["accepted"]
        .as_array()
        .filter(|l| !l.is_empty())
        .ok_or_else(|| error("missing or empty `accepted` list".into()))?;
    list.iter()
        .enumerate()
        .map(|(i, entry)| {
            serde_json::from_value(entry["face_types"].clone())
                .map_err(|e| error(format!("accepted[{i}].face_types: {e}")))
        })
        .collect()
}

/// Face type names through cadai's counters, so `BEZIER`/`BSPLINE` and the non-analytic kinds
/// compare equal on both sides.
pub(crate) fn normalized(m: &SolidMeasurement) -> SolidMeasurement {
    let c = face_types_as_cadai(&m.face_types);
    let face_types = [
        ("PLANE", c.plane),
        ("CYLINDER", c.cylinder),
        ("CONE", c.cone),
        ("SPHERE", c.sphere),
        ("TORUS", c.torus),
        ("BSPLINE", c.spline),
        ("OTHER", c.other),
    ]
    .into_iter()
    .filter(|(_, n)| *n > 0)
    .map(|(k, n)| (k.to_owned(), n))
    .collect();
    SolidMeasurement {
        face_types,
        ..m.clone()
    }
}

/// Score a ModelMania phase using same-unit quantities and a fractional tolerance.
pub fn score_phase(
    valid: bool,
    measured: f64,
    official: f64,
    tolerance: Option<f64>,
) -> Result<bool, String> {
    for (name, value) in [("measured", measured), ("official", official)] {
        if !value.is_finite() || value <= 0.0 {
            return Err(format!("ModelMania: supply a finite positive {name} value"));
        }
    }
    let fraction = tolerance.unwrap_or(0.005);
    if !fraction.is_finite() || fraction < 0.0 {
        return Err("ModelMania: supply a finite nonnegative tolerance fraction".into());
    }
    let lower = (-fraction).mul_add(official, official);
    let upper = fraction.mul_add(official, official);
    Ok(valid && (lower..=upper).contains(&measured))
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

/// Runs every part directory under `root`: evaluates its `model.cad` with `cad-lang` and
/// compares the result with `expected.json`. A missing `model.cad`, `oracle.py` or
/// `expected.json`, a language error or a metric mismatch is a failed part.
pub fn run_suite(root: &Path) -> SuiteReport {
    let mut names = BTreeSet::new();
    if let Ok(entries) = fs::read_dir(root) {
        for e in entries.flatten() {
            if e.path().is_dir() {
                names.insert(e.file_name().to_string_lossy().into_owned());
            }
        }
    }
    let parts = names
        .into_iter()
        .map(|name| {
            let outcome = run_part(&root.join(&name));
            (name, outcome)
        })
        .collect();
    SuiteReport { parts }
}

fn run_part(dir: &Path) -> PartOutcome {
    let problems: Vec<String> = ["model.cad", "oracle.py", "expected.json"]
        .iter()
        .filter(|f| !dir.join(f).is_file())
        .map(|f| {
            let hint = match *f {
                "expected.json" => "generate it with scripts/regen-expected.sh",
                "oracle.py" => "write the part in build123d and bind it to `result`",
                _ => "write the part in the cadai model language (grammar/cad.ebnf)",
            };
            format!("missing {f} in {}; {hint}", dir.display())
        })
        .collect();
    if !problems.is_empty() {
        return Err(problems);
    }
    let expected = fs::read_to_string(dir.join("expected.json"))
        .map_err(|e| e.to_string())
        .and_then(|t| Expected::from_json(&t))
        .map_err(|e| vec![format!("expected.json: {e}")])?;
    let src = fs::read_to_string(dir.join("model.cad"))
        .map_err(|e| vec![format!("model.cad: cannot read ({e})")])?;
    let kernel = OcctKernel;
    let model = cad_lang::eval(&kernel, &src).map_err(|e| {
        vec![format!(
            "model.cad:{}:{}: {} Hint: {}",
            e.line, e.col, e.message, e.hint
        )]
    })?;
    let metrics = kernel
        .metrics(model.result())
        .map_err(|e| vec![format!("metrics: {e}")])?;
    let problems = compare(&metrics, &expected, &TOLERANCES);
    if problems.is_empty() {
        Ok(metrics)
    } else {
        Err(problems)
    }
}
