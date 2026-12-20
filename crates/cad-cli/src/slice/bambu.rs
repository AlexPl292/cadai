//! Bambu Studio: its CLI takes only full preset JSON files (it does not resolve `inherits`),
//! so cadai merges a system preset with its parents from the app's `Resources/profiles`.
//! The statistics come from the header of the G-code it writes (`plate_1.gcode`).

use std::ffi::OsString;
use std::path::{Path, PathBuf};

use serde_json::{Map, Value};

use super::{
    io_error, join_paths, no_bgcode, profile_file, write, Output, Presets, Slicer, Stats, JOB_3MF,
    OUT_DIR,
};

/// The deepest `inherits` chain followed; a longer one is a cycle.
const MAX_DEPTH: usize = 32;

/// The vendor indexes in `dir`: `<Vendor>.json` files next to a `<Vendor>/` directory.
pub(super) fn vendor_indexes(dir: &Path) -> Vec<PathBuf> {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut found: Vec<PathBuf> = entries
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| {
            p.is_file()
                && p.extension().is_some_and(|x| x == "json")
                && p.with_extension("").is_dir()
        })
        .collect();
    found.sort();
    found
}

/// The file of the preset `name` of `ty` listed in a vendor index of `profiles`.
fn preset_path(profiles: &Path, ty: &str, name: &str) -> Option<PathBuf> {
    let list = format!("{ty}_list");
    vendor_indexes(profiles).into_iter().find_map(|index| {
        let v: Value = serde_json::from_str(&std::fs::read_to_string(&index).ok()?).ok()?;
        let entry = v
            .get(&list)?
            .as_array()?
            .iter()
            .find(|e| e.get("name").and_then(Value::as_str) == Some(name))?;
        let sub = entry.get("sub_path")?.as_str()?;
        Some(index.with_extension("").join(sub))
    })
}

/// The system preset `name` of `ty` (`machine`, `process`, `filament`) from the Bambu Studio
/// presets in `profiles`, with its `inherits` chain merged in (a key of the preset wins over
/// the same key of its parent) and `inherits` set to `""`.
pub fn bambu_preset(profiles: &Path, ty: &str, name: &str) -> Result<Value, String> {
    let mut chain: Vec<Map<String, Value>> = Vec::new();
    let mut next = name.to_string();
    while !next.is_empty() {
        if chain.len() == MAX_DEPTH {
            return Err(format!(
                "the Bambu Studio {ty} preset `{name}` has an `inherits` chain longer than \
                 {MAX_DEPTH} (a cycle?) in `{}`",
                profiles.display()
            ));
        }
        let path = preset_path(profiles, ty, &next).ok_or_else(|| {
            if next == name {
                format!(
                    "no Bambu Studio system {ty} preset is named `{name}` (presets in `{}`). \
                     Hint: give the exact preset name as Bambu Studio lists it, or a full \
                     profile JSON file.",
                    profiles.display()
                )
            } else {
                format!(
                    "the Bambu Studio {ty} preset `{name}` inherits `{next}`, which is not \
                     in `{}`",
                    profiles.display()
                )
            }
        })?;
        let text = std::fs::read_to_string(&path)
            .map_err(|e| format!("cannot read the preset `{}`: {e}", path.display()))?;
        let Value::Object(preset) = serde_json::from_str(&text)
            .map_err(|e| format!("cannot read the preset `{}`: {e}", path.display()))?
        else {
            return Err(format!(
                "the preset `{}` is not a JSON object",
                path.display()
            ));
        };
        next = preset
            .get("inherits")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_string();
        chain.push(preset);
    }
    let mut merged = Map::new();
    for preset in chain.into_iter().rev() {
        merged.extend(preset);
    }
    merged.insert("inherits".to_string(), Value::String(String::new()));
    Ok(Value::Object(merged))
}

/// The file to pass for preset `value` of `ty`: an existing file as given, else the merged
/// system preset written to `file`.
fn preset_file(
    slicer: &Slicer,
    value: &str,
    ty: &str,
    file: PathBuf,
    option: &str,
) -> Result<PathBuf, String> {
    if let Some(given) = profile_file(value, option)? {
        return Ok(given);
    }
    let Some(profiles) = &slicer.profiles else {
        return Err(format!(
            "{option}: `{value}` is not a file, and no Bambu Studio system presets were found \
             next to `{}` (its Resources/profiles directory). Hint: run the Bambu Studio app \
             install, or pass a full profile JSON file.",
            slicer.exe.display()
        ));
    };
    let preset = bambu_preset(profiles, ty, value).map_err(|e| format!("{option}: {e}"))?;
    write(&file, &format!("{preset}\n"))?;
    Ok(file)
}

/// The Bambu Studio arguments (see [`super::prepare`]).
pub(super) fn prepare(
    slicer: &Slicer,
    presets: &Presets,
    work: &Path,
    input: &Path,
    output: Output,
) -> Result<Vec<OsString>, String> {
    if output == Output::Bgcode {
        return Err(no_bgcode(slicer.kind));
    }
    let mut settings = vec![preset_file(
        slicer,
        &presets.printer,
        "machine",
        work.join("printer.json"),
        "--printer",
    )?];
    if let Some(process) = &presets.process {
        settings.push(preset_file(
            slicer,
            process,
            "process",
            work.join("process.json"),
            "--process",
        )?);
    }
    let filaments = presets
        .filaments
        .iter()
        .enumerate()
        .map(|(i, f)| {
            preset_file(
                slicer,
                f,
                "filament",
                work.join(format!("filament_{}.json", i + 1)),
                "--filament",
            )
        })
        .collect::<Result<Vec<_>, _>>()?;
    let out_dir = work.join(OUT_DIR);
    std::fs::create_dir_all(&out_dir).map_err(|e| io_error(&out_dir, e))?;
    // Bambu Studio has no --logfile and no --export-statistics: its log goes to the console.
    let mut args: Vec<OsString> = vec![
        "--debug".into(),
        "2".into(),
        "--load-settings".into(),
        join_paths(&settings),
    ];
    if !filaments.is_empty() {
        args.extend(["--load-filaments".into(), join_paths(&filaments)]);
    }
    args.extend([
        "--slice".into(),
        "0".into(),
        "--outputdir".into(),
        out_dir.into(),
    ]);
    if output == Output::GcodeThreeMf {
        args.extend(["--export-3mf".into(), JOB_3MF.into()]);
    }
    args.push(input.into());
    Ok(args)
}

/// Statistics and slicer version from the header of a Bambu Studio G-code file
/// (`; HEADER_BLOCK_START` ... `; HEADER_BLOCK_END`).
pub fn parse_bambu_gcode(text: &str) -> Result<(Stats, Option<String>), String> {
    let mut version = None;
    let (mut time, mut layers, mut length, mut volume, mut weight) = (None, None, None, None, None);
    for line in text.lines().take(200) {
        let Some(line) = line.strip_prefix(';').map(str::trim) else {
            continue;
        };
        if line == "HEADER_BLOCK_END" {
            break;
        }
        let num = |key: &str| {
            line.strip_prefix(key)
                .and_then(|v| v.trim().trim_start_matches(':').trim().parse::<f64>().ok())
        };
        if let Some(v) = line.strip_prefix("BambuStudio ") {
            version = Some(format!("BambuStudio {}", v.trim()));
        }
        if let Some((_, t)) = line.split_once("total estimated time:") {
            time = super::parse_dhms(t.split(';').next().unwrap_or_default());
        }
        layers = layers.or(num("total layer number"));
        length = length.or(num("total filament length [mm]"));
        // The header labels the volume [cm^3] but writes mm³: in the recorded cube,
        // 1398.61 mm of 1.75 mm filament is 3364.0 mm³, the value written.
        volume = volume.or(num("total filament volume [cm^3]"));
        weight = weight.or(num("total filament weight [g]"));
    }
    let missing: Vec<&str> = [
        ("total estimated time", time.is_none()),
        ("total layer number", layers.is_none()),
        ("total filament length [mm]", length.is_none()),
        ("total filament volume [cm^3]", volume.is_none()),
        ("total filament weight [g]", weight.is_none()),
    ]
    .into_iter()
    .filter_map(|(k, m)| m.then_some(k))
    .collect();
    if !missing.is_empty() {
        return Err(format!(
            "the Bambu Studio G-code header lacks: {}. Hint: `cad slice` reads the header of \
             Bambu Studio 2.x G-code.",
            missing.join(", ")
        ));
    }
    Ok((
        Stats {
            time_s: time.unwrap_or_default(),
            layers: layers.unwrap_or_default() as u64,
            length_mm: length.unwrap_or_default(),
            volume_mm3: volume.unwrap_or_default(),
            weight_g: weight.unwrap_or_default(),
        },
        version,
    ))
}
