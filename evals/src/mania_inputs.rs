use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

pub type Bundle = BTreeMap<PathBuf, Vec<u8>>;

pub type Sessions = BTreeMap<u64, (Vec<u8>, std::time::Duration)>;

pub fn run_sessions(
    _root: &Path,
    _scratch: &Path,
    _command: &mut std::process::Command,
) -> Result<Sessions, String> {
    todo!()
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
