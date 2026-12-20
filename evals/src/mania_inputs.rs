use serde_json::Value;
use std::collections::BTreeMap;

use std::path::{Path, PathBuf};

pub const PHASES: [&str; 2] = ["phase1", "phase2"];

/// Phase `phase` of a manifest year has an official answer to score against: the year is
/// complete or the phase is `benchmark_ready`.
pub fn scored(year: &Value, phase: &str) -> bool {
    year["status"] == "complete" || year["benchmark_ready"][phase] == true
}

/// The year has at least one scored phase, so the benchmark runs it.
pub fn runnable(year: &Value) -> bool {
    PHASES.iter().any(|phase| scored(year, phase))
}

/// Like `score_session`, but an unscored phase (see `scored`) is `None` and is not read.
pub fn score_year(year: &Value, report: &Value) -> Result<[Option<bool>; 2], String> {
    let mut passed = [None; 2];
    for (slot, phase) in passed.iter_mut().zip(PHASES) {
        if scored(year, phase) {
            *slot = Some(score_phase_of(year, report, phase)?);
        }
    }
    Ok(passed)
}

/// Each report phase supplies valid and mass_g. Answer tolerance is fractional.
pub fn score_session(year: &Value, report: &Value) -> Result<[bool; 2], String> {
    Ok([
        score_phase_of(year, report, "phase1")?,
        score_phase_of(year, report, "phase2")?,
    ])
}

pub const TIERS: [&str; 2] = ["official", "community"];

fn context(year: &Value, phase: &str) -> Result<String, String> {
    let id = year["year"]
        .as_u64()
        .ok_or("supply a numeric manifest year")?;
    Ok(format!("ModelMania {id} {phase}"))
}

/// The answer a phase is scored against: a mass in grams if the phase has one, else a
/// volume in mm³ (years without material).
pub fn answer<'a>(year: &'a Value, phase: &str) -> Result<&'a Value, String> {
    let entries = year["answers"][phase].as_array();
    let find = |quantity: &str, unit: &str| {
        entries.and_then(|e| {
            e.iter()
                .find(|a| a["quantity"] == quantity && a["unit"] == unit)
        })
    };
    find("mass", "g")
        .or_else(|| find("volume", "mm^3"))
        .ok_or_else(|| {
            let context = context(year, phase).unwrap_or_else(|e| e);
            format!("{context}: supply a mass answer in g or a volume answer in mm^3")
        })
}

/// Tier of the scored answer of a phase: `official` (also when the entry has no `tier`) or
/// `community`. `None` for an unscored phase.
pub fn tier(year: &Value, phase: &str) -> Result<Option<&'static str>, String> {
    if !scored(year, phase) {
        return Ok(None);
    }
    let answer = answer(year, phase)?;
    let name = answer.get("tier").map_or(Some("official"), Value::as_str);
    TIERS
        .into_iter()
        .find(|t| Some(*t) == name)
        .map(Some)
        .ok_or_else(|| {
            format!(
                "{}: supply tier \"official\" or \"community\", got {}",
                context(year, phase).unwrap_or_else(|e| e),
                answer["tier"]
            )
        })
}

fn score_phase_of(year: &Value, report: &Value, phase: &str) -> Result<bool, String> {
    let context = context(year, phase)?;
    let answer = answer(year, phase)?;
    let field = if answer["quantity"] == "mass" {
        "mass_g"
    } else {
        "volume_mm3"
    };
    let tolerance = answer
        .get("tolerance")
        .map(|v| {
            v.as_f64()
                .ok_or_else(|| format!("{context}: supply a numeric tolerance fraction"))
        })
        .transpose()?;
    let number = |v: &Value, field: &str| {
        v[field]
            .as_f64()
            .ok_or_else(|| format!("{context}: supply numeric {field}"))
    };
    let valid = report[phase]["valid"]
        .as_bool()
        .ok_or_else(|| format!("{context}: supply boolean valid"))?;
    // A failed session has no measurement: the phase fails.
    if !valid && report[phase][field].is_null() {
        return Ok(false);
    }
    let measured = number(&report[phase], field)?;
    // Sources that differ slightly each give a value; the phase passes on any of them.
    let mut values = vec![number(answer, "value")?];
    if let Some(alts) = answer.get("alt_values") {
        let alts = alts
            .as_array()
            .ok_or_else(|| format!("{context}: supply alt_values as a list of numbers"))?;
        for alt in alts {
            values.push(
                alt.as_f64()
                    .ok_or_else(|| format!("{context}: supply numeric alt_values, got {alt}"))?,
            );
        }
    }
    let mut passed = false;
    for value in values {
        passed |= crate::score_phase(valid, measured, value, tolerance)
            .map_err(|error| format!("{context}: {error}"))?;
    }
    Ok(passed)
}

pub type Bundle = BTreeMap<PathBuf, Vec<u8>>;

pub type Sessions = BTreeMap<u64, (Vec<u8>, std::time::Duration)>;

/// Publishes the cadai and build123d sessions as `modelmania-<date>.json`.
pub fn publish(
    dir: &Path,
    date: &str,
    manifest: &Value,
    cadai: &Sessions,
    baseline: &Sessions,
) -> Result<(), String> {
    publish_sides(
        dir,
        date,
        manifest,
        &[("cadai", cadai), ("build123d", baseline)],
    )
}

/// Publishes `modelmania-<date>.json`: one side per backend, keyed by its name, each the
/// `summarize` of its sessions.
pub fn publish_sides(
    dir: &Path,
    date: &str,
    manifest: &Value,
    sides: &[(&str, &Sessions)],
) -> Result<(), String> {
    use std::io::Write;
    if date.contains(['/', '\\']) {
        return Err("supply a date without path separators".into());
    }
    let mut run = serde_json::Map::new();
    for (backend, sessions) in sides {
        let side = summarize(manifest, sessions).map_err(|e| format!("{backend}: {e}"))?;
        run.insert((*backend).to_owned(), side);
    }
    let path = dir.join(format!("modelmania-{date}.json"));
    std::fs::create_dir_all(dir)
        .and_then(|_| std::fs::File::create_new(&path))
        .and_then(|mut file| file.write_all(Value::Object(run).to_string().as_bytes()))
        .map_err(|e| format!("publish {}: {e}", path.display()))
}

/// Each session must emit one JSON phase report with integer turns and tokens.
pub fn summarize(manifest: &Value, sessions: &Sessions) -> Result<Value, String> {
    let rows = manifest["years"].as_array().ok_or("check manifest years")?;
    let mut years = serde_json::Map::new();
    let mut counts = [0usize; 2];
    let mut totals = [0usize; 2];
    let mut tier_counts = [[0usize; 2]; TIERS.len()];
    let mut tier_totals = [[0usize; 2]; TIERS.len()];
    for row in rows.iter().filter(|row| runnable(row)) {
        let id = row["year"].as_u64().ok_or("check runnable year number")?;
        if years.contains_key(&id.to_string()) {
            return Err(format!("remove duplicate runnable year {id}"));
        }
        let (bytes, elapsed) = sessions
            .get(&id)
            .ok_or_else(|| format!("run missing session {id}"))?;
        let report: Value =
            serde_json::from_slice(bytes).map_err(|e| format!("{id}: check session JSON: {e}"))?;
        for field in ["turns", "tokens"] {
            if !report[field].is_u64() {
                return Err(format!("{id}: supply nonnegative integer {field}"));
            }
        }
        let passed = score_year(row, &report)?;
        let tiers = [tier(row, PHASES[0])?, tier(row, PHASES[1])?];
        for (i, pass) in passed.into_iter().enumerate() {
            if let Some(pass) = pass {
                counts[i] += usize::from(pass);
                totals[i] += 1;
                let t = TIERS.iter().position(|t| Some(*t) == tiers[i]);
                let t = t.expect("a scored phase has a tier");
                tier_counts[t][i] += usize::from(pass);
                tier_totals[t][i] += 1;
            }
        }
        years.insert(
            id.to_string(),
            serde_json::json!({
                "report": report, "passed": passed, "tier": tiers,
                "wall_ms": elapsed.as_millis() as u64
            }),
        );
    }
    for id in sessions.keys() {
        if !years.contains_key(&id.to_string()) {
            return Err(format!("remove unexpected session {id}"));
        }
    }
    let summary = phase_summary(counts, totals);
    let by_tier: serde_json::Map<String, Value> = TIERS
        .iter()
        .enumerate()
        .map(|(t, name)| {
            let text = phase_summary(tier_counts[t], tier_totals[t]);
            (name.to_string(), Value::from(text))
        })
        .collect();
    Ok(serde_json::json!({"years": years, "summary": summary, "summary_by_tier": by_tier}))
}

/// `phase1 a/n1, phase2 b/n2`: passes out of the years that score each phase.
pub fn phase_summary(counts: [usize; 2], totals: [usize; 2]) -> String {
    format!(
        "phase1 {}/{}, phase2 {}/{}",
        counts[0], totals[0], counts[1], totals[1]
    )
}

pub fn run_sessions(
    root: &Path,
    scratch: &Path,
    command: &mut std::process::Command,
) -> Result<Sessions, String> {
    let mut sessions = Sessions::new();
    for (year, files) in prepare(root)? {
        let dir = scratch.join(format!("mania-{}-{year}", std::process::id()));
        std::fs::create_dir(&dir).map_err(|e| format!("create {}: {e}", dir.display()))?;
        let result = (|| -> std::io::Result<_> {
            for (path, bytes) in files {
                let target = dir.join(path);
                std::fs::create_dir_all(target.parent().unwrap())?;
                std::fs::write(target, bytes)?;
            }
            let start = std::time::Instant::now();
            let output = command
                .current_dir(&dir)
                .stdout(std::process::Stdio::piped())
                .stderr(std::process::Stdio::piped())
                .output()?;
            let elapsed = start.elapsed();
            if !output.status.success() {
                return Err(std::io::Error::other(format!(
                    "{}: {}",
                    output.status,
                    String::from_utf8_lossy(&output.stderr)
                )));
            }
            Ok((output.stdout, elapsed))
        })();
        let cleanup = std::fs::remove_dir_all(&dir);
        let session = result.map_err(|e| format!("{year} session: {e}"))?;
        cleanup.map_err(|e| format!("remove {}: {e}", dir.display()))?;
        sessions.insert(year, session);
    }
    Ok(sessions)
}

fn read(path: &Path) -> Result<Vec<u8>, String> {
    std::fs::read(path).map_err(|e| format!("check {}: {e}", path.display()))
}

/// Read a T013 dataset rooted at bench/modelmania. Only return agent-facing files.
pub fn prepare(root: &Path) -> Result<BTreeMap<u64, Bundle>, String> {
    let root = root
        .canonicalize()
        .map_err(|e| format!("check dataset root: {e}"))?;
    let manifest: serde_json::Value = serde_json::from_slice(&read(&root.join("manifest.json"))?)
        .map_err(|e| format!("check manifest.json: {e}"))?;
    let years = manifest["years"].as_array().ok_or("check manifest years")?;
    let mut bundles = BTreeMap::new();
    for row in years.iter().filter(|row| runnable(row)) {
        let year = row["year"].as_u64().ok_or("check runnable year number")?;
        let drawings = row["sources"]["drawings"]
            .as_array()
            .filter(|d| !d.is_empty())
            .ok_or_else(|| format!("{year}: supply drawings"))?;
        let mut files = Bundle::new();
        let mut add = |relative: PathBuf, destination: &Path| -> Result<(), String> {
            let source = root.join(&relative);
            let actual = source
                .canonicalize()
                .map_err(|e| format!("check {}: {e}", source.display()))?;
            if actual != source {
                return Err(format!("unsafe input path {}", source.display()));
            }
            files.insert(
                Path::new("bench/modelmania").join(destination),
                read(&source)?,
            );
            Ok(())
        };
        add(format!("{year}/task.md").into(), Path::new("task.md"))?;
        for drawing in drawings {
            let file = drawing["file"].as_str().unwrap_or_default();
            if Path::new(file).file_name().and_then(|s| s.to_str()) != Some(file)
                || file.contains(['\\', ':', '\0'])
            {
                return Err(format!(
                    "{year}: unsafe drawing filename {file:?}, use a single filename"
                ));
            }
            let path = PathBuf::from(format!("data/{year}")).join(file);
            add(path.clone(), &path)?;
        }
        bundles.insert(year, files);
    }
    Ok(bundles)
}
