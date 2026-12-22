//! T166: `cad slice` runs an installed slicer CLI (OrcaSlicer) on the part's 3MF.
//!
//! Provenance of expected values:
//! - `tests/fixtures/orcaslicer/*`: output recorded from OrcaSlicer 2.5.4 (see the README
//!   there); the numbers asserted for them are copied from those files.
//! - Arguments: the OrcaSlicer CLI probes written in the task's Research (what makes system
//!   presets resolve headless, absolute `--outputdir`, warnings only in the log).
//! - Live slice: the analytic infill model in `live_slice_of_a_20_mm_cube`.
//!
//! The CLI tests run a fake slicer (a shell script) that writes the recorded fixtures.

use std::ffi::{OsStr, OsString};
use std::path::{Path, PathBuf};
use std::process::{Command, Output as ProcOutput};

use cad_cli::slice::{
    default_locations, find_slicer, parse_log, parse_statistics, prepare, report, Kind, Log,
    Output, Presets, Slicer, Stats,
};
use serde_json::{json, Value};

const PRINTER: &str = "Bambu Lab X1 Carbon 0.4 nozzle";
const PROCESS: &str = "0.20mm Standard @BBL X1C";
const FILAMENT: &str = "Bambu PLA Basic @BBL X1C";
const CUBE: &str = "result = box(20, 20, 20)\n";

fn fixtures() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/orcaslicer")
}

fn fixture(name: &str) -> String {
    std::fs::read_to_string(fixtures().join(name)).unwrap()
}

fn dir(test: &str) -> PathBuf {
    let d = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("slice")
        .join(test);
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

fn touch(path: &Path, text: &str) {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
}

#[cfg(unix)]
fn make_executable(path: &Path) {
    use std::os::unix::fs::PermissionsExt;
    std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o755)).unwrap();
}

fn all_presets() -> Presets {
    Presets {
        printer: PRINTER.to_string(),
        process: Some(PROCESS.to_string()),
        filaments: vec![FILAMENT.to_string()],
    }
}

// ---- finding the slicer ----

#[test]
fn the_override_wins_over_path_and_locations() {
    let d = dir("override");
    // T169: the kind comes from the name (or `--help`), so the override has a slicer name.
    let own = d.join("my-orca-slicer");
    touch(&own, "");
    let on_path = d.join("bin/orca-slicer");
    touch(&on_path, "");
    let s = find_slicer(
        Some(own.as_os_str()),
        Some(d.join("bin").as_os_str()),
        std::slice::from_ref(&on_path),
    )
    .unwrap();
    assert_eq!(s.exe, own);
}

#[test]
fn a_missing_override_is_a_clear_error() {
    let d = dir("override_missing");
    let missing = d.join("nope/OrcaSlicer");
    let e = find_slicer(Some(missing.as_os_str()), None, &[]).unwrap_err();
    for w in ["CADAI_SLICER", missing.to_str().unwrap()] {
        assert!(e.contains(w), "must contain `{w}`: {e}");
    }
}

#[test]
fn path_is_searched_for_the_orca_cli_names() {
    let d = dir("path_search");
    let empty = d.join("empty");
    std::fs::create_dir_all(&empty).unwrap();
    let bin = d.join("bin");
    touch(&bin.join("orca-slicer"), "");
    let path_var = std::env::join_paths([empty.clone(), bin.clone()]).unwrap();
    let s = find_slicer(None, Some(&path_var), &[]).unwrap();
    assert_eq!(s.exe, bin.join("orca-slicer"));

    let bin2 = d.join("bin2");
    touch(&bin2.join("OrcaSlicer"), "");
    let s = find_slicer(None, Some(bin2.as_os_str()), &[]).unwrap();
    assert_eq!(s.exe, bin2.join("OrcaSlicer"));
}

#[test]
fn locations_are_the_fallback_in_order() {
    let d = dir("locations");
    let first = d.join("a/OrcaSlicer");
    let second = d.join("b/OrcaSlicer");
    touch(&second, "");
    let s = find_slicer(
        None,
        Some(d.join("empty").as_os_str()),
        &[first, second.clone()],
    )
    .unwrap();
    assert_eq!(s.exe, second);
}

#[test]
fn the_default_locations_hold_the_macos_app() {
    let l = default_locations();
    assert!(
        l.contains(&PathBuf::from(
            "/Applications/OrcaSlicer.app/Contents/MacOS/OrcaSlicer"
        )),
        "{l:?}"
    );
}

#[test]
fn no_slicer_names_the_supported_slicers_and_how_to_install() {
    let d = dir("none");
    let e = find_slicer(
        None,
        Some(d.as_os_str()),
        &[d.join("Missing.app/Contents/MacOS/OrcaSlicer")],
    )
    .unwrap_err();
    for w in [
        "OrcaSlicer",
        "brew install --cask orcaslicer",
        "https://github.com/OrcaSlicer/OrcaSlicer/releases",
        "CADAI_SLICER",
    ] {
        assert!(e.contains(w), "must contain `{w}`: {e}");
    }
}

#[test]
fn the_system_presets_of_a_macos_app_are_found() {
    let d = dir("profiles");
    let exe = d.join("OrcaSlicer.app/Contents/MacOS/OrcaSlicer");
    touch(&exe, "");
    let profiles = d.join("OrcaSlicer.app/Contents/Resources/profiles");
    touch(&profiles.join("BBL.opc"), "packed");
    let s = find_slicer(Some(exe.as_os_str()), None, &[]).unwrap();
    assert_eq!(s.profiles.as_deref(), Some(profiles.as_path()));

    let bare = d.join("bare/orca-slicer");
    touch(&bare, "");
    let s = find_slicer(Some(bare.as_os_str()), None, &[]).unwrap();
    assert_eq!(s.profiles, None);
}

// ---- output kind ----

#[test]
fn output_kind_comes_from_the_name() {
    assert_eq!(
        Output::of(Path::new("part.gcode.3mf")).unwrap(),
        Output::GcodeThreeMf
    );
    assert_eq!(Output::of(Path::new("PART.GCODE")).unwrap(), Output::Gcode);
    for bad in ["part.3mf", "part.stl", "part"] {
        let e = Output::of(Path::new(bad)).unwrap_err();
        for w in [bad, ".gcode.3mf", ".gcode"] {
            assert!(e.contains(w), "{bad}: must contain `{w}`: {e}");
        }
    }
}

// ---- argument building ----

fn os(p: &Path) -> OsString {
    p.as_os_str().to_owned()
}

fn joined(paths: &[PathBuf]) -> OsString {
    let mut s = OsString::new();
    for (i, p) in paths.iter().enumerate() {
        if i > 0 {
            s.push(";");
        }
        s.push(p);
    }
    s
}

fn read_json(path: &Path) -> Value {
    serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap()
}

fn slicer_with_profiles(d: &Path) -> Slicer {
    let profiles = d.join("profiles");
    touch(&profiles.join("BBL.opc"), "bbl");
    touch(&profiles.join("Prusa.opc"), "prusa");
    touch(&profiles.join("BBL/cli_config.json"), "{}");
    Slicer {
        exe: d.join("OrcaSlicer"),
        kind: Kind::Orca,
        profiles: Some(profiles),
    }
}

#[test]
fn system_preset_names_become_preset_files_and_nothing_else_is_passed() {
    let d = dir("args_names");
    let slicer = slicer_with_profiles(&d);
    let work = d.join("work");
    std::fs::create_dir_all(&work).unwrap();
    let input = work.join("part.3mf");
    touch(&input, "3mf");
    let presets = Presets {
        printer: PRINTER.to_string(),
        process: Some(PROCESS.to_string()),
        filaments: vec![FILAMENT.to_string(), "Generic PETG @BBL X1C".to_string()],
    };
    let args = prepare(&slicer, &presets, &work, &input, Output::GcodeThreeMf).unwrap();
    let expected: Vec<OsString> = vec![
        "--debug".into(),
        "2".into(),
        "--logfile".into(),
        os(&work.join("slicer.log")),
        "--datadir".into(),
        os(&work.join("data")),
        "--load-settings".into(),
        joined(&[work.join("printer.json"), work.join("process.json")]),
        "--load-filaments".into(),
        joined(&[work.join("filament_1.json"), work.join("filament_2.json")]),
        "--slice".into(),
        "0".into(),
        "--export-statistics".into(),
        "--outputdir".into(),
        os(&work.join("out")),
        "--export-3mf".into(),
        "out.gcode.3mf".into(),
        os(&input),
    ];
    assert_eq!(args, expected);
    let preset =
        |ty: &str, name: &str| json!({"type": ty, "name": name, "from": "system", "inherits": ""});
    assert_eq!(
        read_json(&work.join("printer.json")),
        preset("machine", PRINTER)
    );
    assert_eq!(
        read_json(&work.join("process.json")),
        preset("process", PROCESS)
    );
    assert_eq!(
        read_json(&work.join("filament_1.json")),
        preset("filament", FILAMENT)
    );
    assert_eq!(
        read_json(&work.join("filament_2.json")),
        preset("filament", "Generic PETG @BBL X1C")
    );
    assert!(work.join("out").is_dir());
    // The data dir links every packed bundle, and only those.
    let system = work.join("data/system");
    let mut names: Vec<String> = std::fs::read_dir(&system)
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    assert_eq!(names, ["BBL.opc", "Prusa.opc"]);
    assert_eq!(
        std::fs::read_to_string(system.join("BBL.opc")).unwrap(),
        "bbl"
    );
}

#[test]
fn profile_files_are_passed_as_given_and_missing_presets_are_left_out() {
    let d = dir("args_files");
    let work = d.join("work");
    std::fs::create_dir_all(&work).unwrap();
    let input = work.join("part.3mf");
    touch(&input, "3mf");
    let mine = d.join("my printer.json");
    touch(
        &mine,
        r#"{"type":"machine","name":"mine","from":"User","inherits":"x"}"#,
    );
    let slicer = Slicer {
        exe: d.join("orca-slicer"),
        kind: Kind::Orca,
        profiles: None,
    };
    let presets = Presets {
        printer: mine.to_str().unwrap().to_string(),
        process: None,
        filaments: vec![],
    };
    let args = prepare(&slicer, &presets, &work, &input, Output::Gcode).unwrap();
    let expected: Vec<OsString> = vec![
        "--debug".into(),
        "2".into(),
        "--logfile".into(),
        os(&work.join("slicer.log")),
        "--load-settings".into(),
        os(&mine),
        "--slice".into(),
        "0".into(),
        "--export-statistics".into(),
        "--outputdir".into(),
        os(&work.join("out")),
        os(&input),
    ];
    assert_eq!(args, expected);
    assert!(!work.join("printer.json").exists());
}

#[test]
fn a_missing_profile_file_is_a_clear_error() {
    let d = dir("args_missing_file");
    let work = d.join("work");
    std::fs::create_dir_all(&work).unwrap();
    let input = work.join("part.3mf");
    touch(&input, "3mf");
    let slicer = Slicer {
        exe: d.join("orca-slicer"),
        kind: Kind::Orca,
        profiles: None,
    };
    let missing = d.join("nope/printer.json");
    let presets = Presets {
        printer: missing.to_str().unwrap().to_string(),
        ..Presets::default()
    };
    let e = prepare(&slicer, &presets, &work, &input, Output::Gcode).unwrap_err();
    assert!(e.contains(missing.to_str().unwrap()), "{e}");
    assert!(e.contains("--printer"), "{e}");
}

// ---- output parsing ----

#[test]
fn statistics_give_time_layers_and_filament() {
    let s = parse_statistics(&fixture("cube.statistics.json")).unwrap();
    // Values of `summary` in the recorded file.
    assert_eq!(
        s,
        Stats {
            time_s: 1752.578,
            layers: 100,
            length_mm: 1321.37,
            volume_mm3: 3178.256,
            weight_g: 3.9569,
        }
    );
}

#[test]
fn malformed_statistics_are_errors() {
    let e = parse_statistics("not json").unwrap_err();
    assert!(e.contains("statistics"), "{e}");
    let e = parse_statistics(r#"{"version": 1}"#).unwrap_err();
    assert!(e.contains("summary"), "{e}");
}

#[test]
fn the_log_gives_version_and_warnings() {
    let l = parse_log(&fixture("tee.log"));
    assert_eq!(
        l,
        Log {
            version: Some("OrcaSlicer 2.5.4".to_string()),
            warnings: vec![
                "The acceleration setting exceeds the printer's maximum acceleration \
                 (machine_max_acceleration_extruding). Orca will automatically cap the \
                 acceleration speed to ensure it doesn't surpass the printer's capabilities. \
                 You can adjust the machine_max_acceleration_extruding value in your \
                 printer's configuration to get higher speeds."
                    .to_string(),
                "It seems object Object_1 has a floating cantilever. Please re-orient the \
                 object or enable support generation."
                    .to_string(),
            ],
            errors: vec![],
        }
    );
}

#[test]
fn the_log_gives_errors() {
    let l = parse_log(&fixture("bad.log"));
    assert_eq!(l.version.as_deref(), Some("OrcaSlicer 2.5.4"));
    assert_eq!(l.warnings, Vec::<String>::new());
    assert_eq!(
        l.errors,
        vec![
            "Relative extruder addressing requires resetting the extruder position at each \
              layer to prevent loss of floating point accuracy. Add \"G92 E0\" to layer_gcode."
                .to_string()
        ]
    );
}

fn cube_stats() -> Stats {
    parse_statistics(&fixture("cube.statistics.json")).unwrap()
}

#[test]
fn the_report_has_time_filament_layers_presets_and_warnings() {
    let r = report(
        &cube_stats(),
        &parse_log(&fixture("tee.log")),
        &all_presets(),
        Path::new("/x/cube.gcode.3mf"),
    );
    // 1752.578 s rounds to 1753 s = 29 min 13 s; 1321.37 mm = 1.32 m; 3178.256 mm³ = 3.18 cm³.
    let expected = "sliced /x/cube.gcode.3mf with OrcaSlicer 2.5.4: time 29m 13s, \
                    filament 3.96 g, 1.32 m, 3.18 cm³, layers 100\n\
                    presets: printer `Bambu Lab X1 Carbon 0.4 nozzle`, process \
                    `0.20mm Standard @BBL X1C`, filament `Bambu PLA Basic @BBL X1C`\n\
                    warning: The acceleration setting exceeds the printer's maximum \
                    acceleration (machine_max_acceleration_extruding). Orca will \
                    automatically cap the acceleration speed to ensure it doesn't surpass \
                    the printer's capabilities. You can adjust the \
                    machine_max_acceleration_extruding value in your printer's \
                    configuration to get higher speeds.\n\
                    warning: It seems object Object_1 has a floating cantilever. Please \
                    re-orient the object or enable support generation.\n";
    assert_eq!(r, expected);
}

#[test]
fn the_report_says_when_the_slicer_used_built_in_settings() {
    let presets = Presets {
        printer: PRINTER.to_string(),
        ..Presets::default()
    };
    let r = report(
        &cube_stats(),
        &Log::default(),
        &presets,
        Path::new("cube.gcode"),
    );
    assert!(r.starts_with("sliced cube.gcode: time 29m 13s"), "{r}");
    for w in ["no --process", "no --filament", "built-in"] {
        assert!(r.contains(w), "must contain `{w}`: {r}");
    }
}

#[test]
fn long_times_have_hours() {
    let stats = Stats {
        time_s: 3725.2,
        ..cube_stats()
    };
    let r = report(
        &stats,
        &Log::default(),
        &all_presets(),
        Path::new("a.gcode"),
    );
    assert!(r.contains("time 1h 2m 5s,"), "{r}");
}

// ---- the command, with a fake slicer ----

/// A fake OrcaSlicer: records its arguments and a copy of its input 3MF, then acts by
/// `FAKE_MODE`: `ok` writes the recorded cube output, `bad` the recorded failure (exit
/// 205), `nostats` succeeds without a statistics file, `hang` runs 300 s
/// and then writes `<exe>.ended`.
#[cfg(unix)]
fn fake_slicer(d: &Path) -> PathBuf {
    let exe = d.join("fake/orca-slicer");
    let f = fixtures();
    let f = f.to_str().unwrap();
    let script = format!(
        r#"#!/bin/sh
: > "$FAKE_ARGS"
for a in "$@"; do printf '%s\n' "$a" >> "$FAKE_ARGS"; done
out=""; log=""; three=""; input=""
while [ $# -gt 0 ]; do
  case "$1" in
    --outputdir) out="$2"; shift 2 ;;
    --logfile) log="$2"; shift 2 ;;
    --export-3mf) three="$2"; shift 2 ;;
    --debug|--datadir|--load-settings|--load-filaments|--slice) shift 2 ;;
    --export-statistics) shift ;;
    *) input="$1"; shift ;;
  esac
done
cp "$input" "$FAKE_INPUT"
case "$FAKE_MODE" in
  ok)
    cp '{f}/cube.log' "$log"
    cp '{f}/cube.statistics.json' "$out/plate_1.statistics.json"
    printf '; fake gcode\n' > "$out/plate_1.gcode"
    if [ -n "$three" ]; then printf 'fake gcode 3mf\n' > "$out/$three"; fi
    exit 0 ;;
  nostats)
    cp '{f}/cube.log' "$log"
    printf '; fake gcode\n' > "$out/plate_1.gcode"
    exit 0 ;;
  bad)
    cp '{f}/bad.log' "$log"
    cat '{f}/bad.stdout'
    exit 205 ;;
  hang)
    i=0
    while [ $i -lt 300 ]; do sleep 1; i=$((i + 1)); done
    : > "$0.ended"
    exit 0 ;;
esac
exit 3
"#
    );
    touch(&exe, &script);
    make_executable(&exe);
    exe
}

#[cfg(unix)]
struct Run {
    out: ProcOutput,
    args: Vec<String>,
    input: PathBuf,
}

#[cfg(unix)]
fn run_fake(test: &str, mode: &str, args: &[&str]) -> (PathBuf, Run) {
    let d = dir(test);
    let exe = fake_slicer(&d);
    let part = d.join("cube.cad");
    touch(&part, CUBE);
    let args: Vec<String> = args
        .iter()
        .map(|a| a.replace("{d}", d.to_str().unwrap()))
        .collect();
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_cad"));
    cmd.arg("slice").arg(&part).args(&args);
    cmd.env("CADAI_SLICER", &exe)
        .env("FAKE_MODE", mode)
        .env("FAKE_ARGS", d.join("args.txt"))
        .env("FAKE_INPUT", d.join("input.3mf"));
    let out = cmd.output().expect("run cad");
    let recorded = std::fs::read_to_string(d.join("args.txt")).unwrap_or_default();
    let run = Run {
        out,
        args: recorded.lines().map(str::to_string).collect(),
        input: d.join("input.3mf"),
    };
    (d, run)
}

fn text(o: &ProcOutput) -> String {
    format!(
        "exit {:?}\nstdout:\n{}\nstderr:\n{}",
        o.status.code(),
        String::from_utf8_lossy(&o.stdout),
        String::from_utf8_lossy(&o.stderr)
    )
}

#[cfg(unix)]
#[test]
fn slice_writes_the_print_job_and_reports_it() {
    let (d, r) = run_fake(
        "cli_ok",
        "ok",
        &[
            "--printer",
            PRINTER,
            "--process",
            PROCESS,
            "--filament",
            FILAMENT,
            "-o",
            "{d}/cube.gcode.3mf",
        ],
    );
    let t = text(&r.out);
    assert_eq!(r.out.status.code(), Some(0), "{t}");
    let stdout = String::from_utf8_lossy(&r.out.stdout);
    for w in [
        "time 29m 13s",
        "3.96 g, 1.32 m, 3.18 cm³",
        "layers 100",
        "warning: The acceleration setting exceeds",
        PROCESS,
    ] {
        assert!(stdout.contains(w), "must contain `{w}`: {t}");
    }
    assert_eq!(
        std::fs::read_to_string(d.join("cube.gcode.3mf")).unwrap(),
        "fake gcode 3mf\n"
    );
    // The slicer got the part as a 3MF (a ZIP container).
    let input = std::fs::read(&r.input).unwrap();
    assert_eq!(&input[0..4], b"PK\x03\x04");
    // Only the CLI options of the Research list reach the slicer.
    let allowed = [
        "--debug",
        "--logfile",
        "--datadir",
        "--load-settings",
        "--load-filaments",
        "--slice",
        "--export-statistics",
        "--outputdir",
        "--export-3mf",
    ];
    for a in r.args.iter().filter(|a| a.starts_with("--")) {
        assert!(
            allowed.contains(&a.as_str()),
            "unexpected slicer option {a}"
        );
    }
}

#[cfg(unix)]
#[test]
fn slice_to_plain_gcode() {
    let (d, r) = run_fake(
        "cli_gcode",
        "ok",
        &["--printer", PRINTER, "-o", "{d}/cube.gcode"],
    );
    assert_eq!(r.out.status.code(), Some(0), "{}", text(&r.out));
    assert_eq!(
        std::fs::read_to_string(d.join("cube.gcode")).unwrap(),
        "; fake gcode\n"
    );
    assert!(!r.args.iter().any(|a| a == "--export-3mf"), "{:?}", r.args);
}

#[cfg(unix)]
#[test]
fn a_failed_slice_shows_the_slicer_message_and_a_preset_hint() {
    let (d, r) = run_fake(
        "cli_bad",
        "bad",
        &[
            "--printer",
            "No Such Printer 0.4 nozzle",
            "-o",
            "{d}/cube.gcode.3mf",
        ],
    );
    let t = text(&r.out);
    assert_eq!(r.out.status.code(), Some(1), "{t}");
    let stderr = String::from_utf8_lossy(&r.out.stderr);
    for w in [
        "205",
        "Relative extruder addressing requires resetting",
        "No Such Printer 0.4 nozzle",
        "preset",
    ] {
        assert!(stderr.contains(w), "must contain `{w}`: {t}");
    }
    assert!(!d.join("cube.gcode.3mf").exists());
}

#[cfg(unix)]
#[test]
fn a_hanging_slicer_is_stopped_by_the_timeout() {
    let (d, r) = run_fake(
        "cli_hang",
        "hang",
        &[
            "--printer",
            PRINTER,
            "-o",
            "{d}/cube.gcode.3mf",
            "--timeout",
            "1",
        ],
    );
    let t = text(&r.out);
    assert_eq!(r.out.status.code(), Some(1), "{t}");
    assert!(
        !d.join("fake/orca-slicer.ended").exists(),
        "the slicer ran to its end before `cad` returned: {t}"
    );
    let stderr = String::from_utf8_lossy(&r.out.stderr);
    for w in ["did not finish", "--timeout"] {
        assert!(stderr.contains(w), "must contain `{w}`: {t}");
    }
}

#[cfg(unix)]
#[test]
fn a_slice_without_statistics_is_an_error() {
    let (_d, r) = run_fake(
        "cli_nostats",
        "nostats",
        &["--printer", PRINTER, "-o", "{d}/cube.gcode.3mf"],
    );
    let t = text(&r.out);
    assert_eq!(r.out.status.code(), Some(1), "{t}");
    assert!(
        String::from_utf8_lossy(&r.out.stderr).contains("statistics"),
        "{t}"
    );
}

/// Review check: a user profile that `inherits` a system preset does not resolve in the
/// OrcaSlicer CLI (Research: "Preset was not found in the loaded bundle"). The error must
/// say so and name the inherited preset, not only the system-name hint.
#[cfg(unix)]
#[test]
fn an_inheriting_profile_file_gets_a_clear_error() {
    let (_d, r) = run_fake(
        "cli_inherits",
        "bad",
        &["--printer", "{d}/my.json", "-o", "{d}/cube.gcode.3mf"],
    );
    // `run_fake` writes the part before the profile exists; write it and rerun.
    let d = Path::new(env!("CARGO_TARGET_TMPDIR")).join("slice/cli_inherits");
    touch(
        &d.join("my.json"),
        &format!(r#"{{"type":"machine","name":"My X1C","from":"User","inherits":"{PRINTER}"}}"#),
    );
    let o = Command::new(env!("CARGO_BIN_EXE_cad"))
        .arg("slice")
        .arg(d.join("cube.cad"))
        .args(["--printer"])
        .arg(d.join("my.json"))
        .arg("-o")
        .arg(d.join("cube.gcode.3mf"))
        .env("CADAI_SLICER", d.join("fake/orca-slicer"))
        .env("FAKE_MODE", "bad")
        .env("FAKE_ARGS", d.join("args.txt"))
        .env("FAKE_INPUT", d.join("input.3mf"))
        .output()
        .unwrap();
    let _ = r;
    let t = text(&o);
    assert_eq!(o.status.code(), Some(1), "{t}");
    let stderr = String::from_utf8_lossy(&o.stderr);
    for w in ["inherits", PRINTER, "my.json"] {
        assert!(stderr.contains(w), "must contain `{w}`: {t}");
    }
}

/// Review check: an output in a missing directory must be reported with that directory,
/// not with a deleted temp path of the slicer run.
#[cfg(unix)]
#[test]
fn an_output_in_a_missing_directory_names_that_directory() {
    let (d, r) = run_fake(
        "cli_missing_out_dir",
        "ok",
        &["--printer", PRINTER, "-o", "{d}/sub/cube.gcode"],
    );
    let t = text(&r.out);
    assert_eq!(r.out.status.code(), Some(1), "{t}");
    let stderr = String::from_utf8_lossy(&r.out.stderr);
    assert!(stderr.contains(d.join("sub").to_str().unwrap()), "{t}");
    assert!(!stderr.contains("cadai-slice-"), "{t}");
}

fn cad_slice(env_slicer: &OsStr, args: &[&str]) -> ProcOutput {
    Command::new(env!("CARGO_BIN_EXE_cad"))
        .arg("slice")
        .args(args)
        .env("CADAI_SLICER", env_slicer)
        .output()
        .expect("run cad")
}

#[test]
fn a_missing_cadai_slicer_file_is_a_clear_error() {
    let d = dir("cli_missing_override");
    let part = d.join("cube.cad");
    touch(&part, CUBE);
    let missing = d.join("no-slicer");
    let out = d.join("cube.gcode.3mf");
    let o = cad_slice(
        missing.as_os_str(),
        &[
            part.to_str().unwrap(),
            "--printer",
            PRINTER,
            "-o",
            out.to_str().unwrap(),
        ],
    );
    let t = text(&o);
    assert_eq!(o.status.code(), Some(1), "{t}");
    for w in ["CADAI_SLICER", missing.to_str().unwrap()] {
        assert!(t.contains(w), "must contain `{w}`: {t}");
    }
}

#[test]
fn slice_usage_errors_name_the_missing_option() {
    let d = dir("cli_usage");
    let part = d.join("cube.cad");
    touch(&part, CUBE);
    let p = part.to_str().unwrap();
    let nothing = OsStr::new("/nonexistent/slicer");
    let o = cad_slice(nothing, &[p, "-o", "x.gcode.3mf"]);
    assert_eq!(o.status.code(), Some(2), "{}", text(&o));
    assert!(text(&o).contains("--printer"), "{}", text(&o));
    let o = cad_slice(nothing, &[p, "--printer", PRINTER]);
    assert_eq!(o.status.code(), Some(2), "{}", text(&o));
    assert!(text(&o).contains("-o <out"), "{}", text(&o));
    let o = cad_slice(nothing, &[p, "--printer", PRINTER, "-o", "x.3mf"]);
    assert_eq!(o.status.code(), Some(2), "{}", text(&o));
    assert!(text(&o).contains(".gcode.3mf"), "{}", text(&o));
}

#[test]
fn help_lists_slice() {
    let o = Command::new(env!("CARGO_BIN_EXE_cad"))
        .arg("help")
        .output()
        .unwrap();
    let t = String::from_utf8_lossy(&o.stdout);
    for w in [
        "slice <file.cad>",
        "--printer",
        "--process",
        "--filament",
        "CADAI_SLICER",
    ] {
        assert!(t.contains(w), "must contain `{w}`: {t}");
    }
}

// ---- live slice ----

/// One live slice of a 20 mm cube with the system presets of the fixtures, when a slicer is
/// installed (the owner's machine has OrcaSlicer 2.5.4).
///
/// Infill model, from the settings of process `0.20mm Standard @BBL X1C` (G-code config
/// block of the recorded run): 2 wall loops of line width w = 0.42 mm (Orca's default for a
/// 0.4 mm nozzle), 3 bottom and 4 top solid layers of 0.2 mm, sparse infill 20 %.
///   core side   c = 20 − 2·2·0.42 = 18.32 mm
///   core height h = 20 − (3 + 4)·0.2 = 18.6 mm
///   V_model = 20³ − (1 − 0.20)·c²·h = 8000 − 0.8·335.6224·18.6 = 3005.9 mm³
/// The model ignores wall overlap, bridges and the skirt: the filament volume must be within
/// 15 % of V_model. Layers: 20 mm / 0.2 mm = 100.
#[test]
fn live_slice_of_a_20_mm_cube() {
    let path = std::env::var_os("PATH");
    let over = std::env::var_os("CADAI_SLICER");
    let slicer = match find_slicer(over.as_deref(), path.as_deref(), &default_locations()) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("skip: no slicer installed: {e}");
            return;
        }
    };
    let d = dir("live");
    let part = d.join("cube.cad");
    touch(&part, CUBE);
    let out = d.join("cube.gcode.3mf");
    let o = cad_slice(
        slicer.exe.as_os_str(),
        &[
            part.to_str().unwrap(),
            "--printer",
            PRINTER,
            "--process",
            PROCESS,
            "--filament",
            FILAMENT,
            "-o",
            out.to_str().unwrap(),
            "--timeout",
            "300",
        ],
    );
    let t = text(&o);
    assert_eq!(o.status.code(), Some(0), "{t}");
    assert!(out.is_file(), "{t}");
    let stdout = String::from_utf8_lossy(&o.stdout);
    let first = stdout.lines().next().unwrap_or_default();
    let cm3: f64 = first
        .split(" cm³")
        .next()
        .and_then(|s| s.rsplit(' ').next())
        .and_then(|s| s.parse().ok())
        .unwrap_or_else(|| panic!("no cm³ value: {t}"));
    let layers: u64 = first
        .split("layers ")
        .nth(1)
        .and_then(|s| s.trim().parse().ok())
        .unwrap_or_else(|| panic!("no layer count: {t}"));
    let c = 20.0 - 2.0 * 2.0 * 0.42;
    let h = 20.0 - 7.0 * 0.2;
    let model = 8000.0 - 0.8 * c * c * h;
    let v = cm3 * 1000.0;
    assert!(
        (v - model).abs() <= 0.15 * model,
        "filament {v} mm³, model {model} mm³: {t}"
    );
    assert_eq!(layers, 100, "{t}");
}
