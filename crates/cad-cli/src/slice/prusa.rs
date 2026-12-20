//! PrusaSlicer: system presets by name resolve only through a `--datadir` whose
//! `PrusaSlicer.ini` installs the printer model and the filament (an uninstalled preset is
//! silently replaced by the defaults), so cadai builds that data directory from the app's
//! `<Vendor>.ini` bundles. The statistics come from the G-code it writes, text or binary.

use std::ffi::OsString;
use std::path::{Path, PathBuf};

use super::{
    bgcode, io_error, link, profile_file, write, Log, Output, Presets, Slicer, Stats, OUT_DIR,
};

/// The vendor bundles (`*.ini` files) in `dir`, sorted.
pub(super) fn vendor_bundles(dir: &Path) -> Vec<PathBuf> {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut found: Vec<PathBuf> = entries
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.is_file() && p.extension().is_some_and(|x| x == "ini"))
        .collect();
    found.sort();
    found
}

/// The printer models of a vendor bundle with their variants (nozzle sizes), in file order:
/// the `variants` of each `[printer_model:<id>]` section.
fn printer_models(bundle: &str) -> Vec<(String, Vec<String>)> {
    let mut models: Vec<(String, Vec<String>)> = Vec::new();
    let mut current: Option<String> = None;
    for line in bundle.lines().map(str::trim) {
        if line.starts_with('[') {
            current = line
                .strip_prefix("[printer_model:")
                .and_then(|s| s.strip_suffix(']'))
                .map(str::to_string);
            continue;
        }
        let Some(id) = &current else { continue };
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };
        if key.trim() == "variants" {
            let variants = value
                .split(';')
                .map(str::trim)
                .filter(|v| !v.is_empty())
                .map(str::to_string)
                .collect();
            models.push((id.clone(), variants));
        }
    }
    models
}

/// `variant` as PrusaSlicer writes a list item (quoted when it holds a separator).
fn list_item(variant: &str) -> String {
    if variant.contains([' ', ';', '"', '\\']) {
        format!("\"{}\"", variant.replace('\\', "\\\\").replace('"', "\\\""))
    } else {
        variant.to_string()
    }
}

/// The `PrusaSlicer.ini` that installs every printer model of `bundles` and `filaments`.
fn app_config(bundles: &[PathBuf], filaments: &[String]) -> Result<String, String> {
    let mut ini = String::from("[filaments]\n");
    let mut seen = Vec::new();
    for f in filaments {
        if !seen.contains(&f) {
            ini.push_str(&format!("{f} = 1\n"));
            seen.push(f);
        }
    }
    for b in bundles {
        let bytes = std::fs::read(b).map_err(|e| format!("cannot read `{}`: {e}", b.display()))?;
        let models = printer_models(&String::from_utf8_lossy(&bytes));
        if models.is_empty() {
            continue;
        }
        let vendor = b.file_stem().unwrap_or_default().to_string_lossy();
        ini.push_str(&format!("\n[vendor:{vendor}]\n"));
        for (id, variants) in models {
            let list: Vec<String> = variants.iter().map(|v| list_item(v)).collect();
            ini.push_str(&format!("model:{id} = {}\n", list.join(";")));
        }
    }
    Ok(ini)
}

/// The G-code file PrusaSlicer writes for `output` in the work directory `work`.
pub(super) fn output_file(work: &Path, output: Output) -> PathBuf {
    work.join(OUT_DIR).join(match output {
        Output::Bgcode => "out.bgcode",
        Output::Gcode | Output::GcodeThreeMf => "out.gcode",
    })
}

/// The PrusaSlicer arguments (see [`super::prepare`]).
pub(super) fn prepare(
    slicer: &Slicer,
    presets: &Presets,
    work: &Path,
    input: &Path,
    output: Output,
) -> Result<Vec<OsString>, String> {
    if output == Output::GcodeThreeMf {
        return Err(
            "PrusaSlicer cannot write a print job (.gcode.3mf). Hint: slice to .gcode (text \
             G-code) or .bgcode (binary G-code)."
                .to_string(),
        );
    }
    let mut all = vec![("--printer", presets.printer.as_str())];
    all.extend(presets.process.iter().map(|p| ("--process", p.as_str())));
    all.extend(presets.filaments.iter().map(|f| ("--filament", f.as_str())));
    let mut files = Vec::new();
    let mut names = Vec::new();
    for (option, value) in &all {
        match profile_file(value, option)? {
            Some(file) => files.push(file),
            None => names.push((*option, *value)),
        }
    }
    let mut args: Vec<OsString> = Vec::new();
    if names.is_empty() {
        for f in files {
            args.extend(["--load".into(), f.into()]);
        }
    } else if !files.is_empty() {
        let file = all
            .iter()
            .find(|(_, v)| !names.iter().any(|(_, n)| n == v))
            .map_or("", |(_, v)| *v);
        let (option, name) = names[0];
        return Err(format!(
            "PrusaSlicer takes the presets either all as system preset names or all as \
             profile files, not mixed: `{file}` is a file and `{name}` ({option}) a name. \
             Hint: give all three by name, or export them from PrusaSlicer as .ini files."
        ));
    } else {
        let mut missing = Vec::new();
        if presets.process.is_none() {
            missing.push("--process");
        }
        if presets.filaments.is_empty() {
            missing.push("--filament");
        }
        if !missing.is_empty() {
            return Err(format!(
                "PrusaSlicer resolves system presets by name only as a full set: --printer, \
                 --process and --filament (missing: {}). Hint: add the print and filament \
                 preset names that PrusaSlicer lists for printer `{}`.",
                missing.join(", "),
                presets.printer
            ));
        }
        let Some(profiles) = &slicer.profiles else {
            return Err(format!(
                "--printer: `{}` is not a file, and no PrusaSlicer system presets were found \
                 next to `{}` (its Resources/profiles directory). Hint: reinstall the \
                 PrusaSlicer app, or pass profile .ini files.",
                presets.printer,
                slicer.exe.display()
            ));
        };
        let data = work.join("data");
        let vendor = data.join("vendor");
        std::fs::create_dir_all(&vendor).map_err(|e| io_error(&vendor, e))?;
        let bundles = vendor_bundles(profiles);
        for b in &bundles {
            let to = vendor.join(b.file_name().unwrap_or_default());
            link(b, &to).map_err(|e| io_error(&to, e))?;
        }
        write(
            &data.join("PrusaSlicer.ini"),
            &app_config(&bundles, &presets.filaments)?,
        )?;
        args.extend(["--datadir".into(), data.into()]);
        args.extend(["--printer-profile".into(), presets.printer.clone().into()]);
        if let Some(p) = &presets.process {
            args.extend(["--print-profile".into(), p.clone().into()]);
        }
        for f in &presets.filaments {
            args.extend(["--material-profile".into(), f.clone().into()]);
        }
    }
    let out_dir = work.join(OUT_DIR);
    std::fs::create_dir_all(&out_dir).map_err(|e| io_error(&out_dir, e))?;
    // The output name decides text or binary G-code; without the option the printer
    // preset decides (MK4 presets write binary G-code).
    args.push(match output {
        Output::Bgcode => "--binary-gcode".into(),
        _ => "--no-binary-gcode".into(),
    });
    args.extend([
        "--export-gcode".into(),
        "--output".into(),
        output_file(work, output).into(),
        input.into(),
    ]);
    Ok(args)
}

/// The sum of a value list such as `1289.94, 0.00`.
fn sum(value: &str) -> Option<f64> {
    value.split(',').map(|v| v.trim().parse::<f64>().ok()).sum()
}

/// The value of `key` in `key = value` (G-code comment, `;` removed) or `key=value`
/// (binary G-code metadata) lines.
fn value_of<'a>(lines: &[&'a str], key: &str) -> Option<&'a str> {
    lines.iter().find_map(|l| {
        let (k, v) = l.split_once('=')?;
        (k.trim() == key).then_some(v.trim())
    })
}

/// Statistics and slicer version from a PrusaSlicer G-code file (text or binary). Layers
/// are the `;LAYER_CHANGE` lines of the G-code.
pub fn parse_prusa_gcode(bytes: &[u8]) -> Result<(Stats, Option<String>), String> {
    let binary = !bytes.is_empty() && b"GCDE".starts_with(&bytes[..bytes.len().min(4)]);
    let (meta, version, gcode) = if binary {
        let b = bgcode::read(bytes)?;
        if b.printer_metadata.is_empty() {
            return Err(
                "the binary G-code has no printer metadata block (print time, filament)"
                    .to_string(),
            );
        }
        let version = b
            .file_metadata
            .lines()
            .find_map(|l| l.strip_prefix("Producer="))
            .map(|v| v.trim().to_string());
        (b.printer_metadata, version, b.gcode)
    } else {
        let text = String::from_utf8_lossy(bytes).into_owned();
        let version = text
            .lines()
            .next()
            .and_then(|l| l.strip_prefix("; generated by "))
            .map(|v| v.split(" on ").next().unwrap_or(v).trim().to_string());
        let meta: String = text
            .lines()
            .filter_map(|l| l.strip_prefix(';'))
            .map(|l| format!("{l}\n"))
            .collect();
        (meta, version, text)
    };
    let lines: Vec<&str> = meta.lines().collect();
    let num = |key: &str| value_of(&lines, key).and_then(sum);
    let time =
        value_of(&lines, "estimated printing time (normal mode)").and_then(super::parse_dhms);
    let length = num("filament used [mm]");
    let volume = num("filament used [cm3]");
    let weight = num("total filament used [g]").or_else(|| num("filament used [g]"));
    let what = if binary { "binary G-code" } else { "G-code" };
    let missing: Vec<&str> = [
        ("estimated printing time (normal mode)", time.is_none()),
        ("filament used [mm]", length.is_none()),
        ("filament used [cm3]", volume.is_none()),
        ("filament used [g]", weight.is_none()),
    ]
    .into_iter()
    .filter_map(|(k, m)| m.then_some(k))
    .collect();
    if !missing.is_empty() {
        return Err(format!(
            "the PrusaSlicer {what} lacks: {}. Hint: `cad slice` reads the statistics \
             PrusaSlicer 2.x writes into its G-code.",
            missing.join(", ")
        ));
    }
    let layers = gcode
        .lines()
        .filter(|l| l.trim() == ";LAYER_CHANGE")
        .count() as u64;
    Ok((
        Stats {
            time_s: time.unwrap_or_default(),
            layers,
            length_mm: length.unwrap_or_default(),
            volume_mm3: volume.unwrap_or_default() * 1000.0,
            weight_g: weight.unwrap_or_default(),
        },
        version,
    ))
}

/// Warnings (`print warning: ...`) and errors (`Error while loading config from profiles:
/// ...`) from the PrusaSlicer console output; continuation lines are joined with a space.
/// Progress lines (`10 => ...`) and Boost.Log lines are skipped.
pub fn parse_prusa_output(text: &str) -> Log {
    enum Kind {
        Warning,
        Error,
    }
    fn push(log: &mut Log, record: Option<(Kind, String)>) {
        match record {
            Some((Kind::Warning, t)) => log.warnings.push(t.trim().to_string()),
            Some((Kind::Error, t)) => log.errors.push(t.trim().to_string()),
            None => {}
        }
    }
    fn progress(line: &str) -> bool {
        line.split_once(" => ").is_some_and(|(n, _)| {
            let n = n.trim().trim_end_matches('%');
            !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit())
        })
    }
    let mut log = Log::default();
    let mut record: Option<(Kind, String)> = None;
    for line in text.lines().map(str::trim) {
        if line.is_empty() || progress(line) || super::strip_log_prefix(line).0 {
            continue;
        }
        if let Some(t) = line.strip_prefix("print warning:") {
            push(&mut log, record.take());
            record = Some((Kind::Warning, t.trim().to_string()));
        } else if let Some(t) = line.strip_prefix("Error while loading config from profiles:") {
            push(&mut log, record.take());
            record = Some((Kind::Error, t.trim().to_string()));
        } else if line.starts_with("Slicing result exported to ") {
            push(&mut log, record.take());
        } else if let Some((_, t)) = record.as_mut() {
            if !t.is_empty() {
                t.push(' ');
            }
            t.push_str(line);
        }
    }
    push(&mut log, record);
    log
}
