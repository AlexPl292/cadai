use serde_json::Value;
use std::collections::BTreeMap;

use std::path::{Path, PathBuf};

/// Each report phase supplies valid and mass_g. Answer tolerance is fractional.
pub fn score_session(year: &Value, report: &Value) -> Result<[bool; 2], String> {
    let id = year["year"]
        .as_u64()
        .ok_or("supply a numeric manifest year")?;
    let score = |phase: &str| {
        let context = format!("ModelMania {id} {phase}");
        let answer = year["answers"][phase]
            .as_array()
            .and_then(|entries| {
                entries
                    .iter()
                    .find(|a| a["quantity"] == "mass" && a["unit"] == "g")
            })
            .ok_or_else(|| format!("{context}: supply an official mass in grams"))?;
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
        crate::score_phase(
            valid,
            number(&report[phase], "mass_g")?,
            number(answer, "value")?,
            tolerance,
        )
        .map_err(|error| format!("{context}: {error}"))
    };
    Ok([score("phase1")?, score("phase2")?])
}

pub type Bundle = BTreeMap<PathBuf, Vec<u8>>;

pub type Sessions = BTreeMap<u64, (Vec<u8>, std::time::Duration)>;

pub fn summarize(_manifest: &Value, _sessions: &Sessions) -> Result<Value, String> {
    todo!()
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
    for row in years.iter().filter(|row| row["status"] == "complete") {
        let year = row["year"].as_u64().ok_or("check complete year number")?;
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
