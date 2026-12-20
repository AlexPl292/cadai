//! T169: `cad slice` with Bambu Studio and PrusaSlicer next to OrcaSlicer.
//!
//! Provenance of expected values:
//! - `tests/fixtures/bambustudio/*`, `tests/fixtures/prusaslicer/*`: output recorded from
//!   Bambu Studio 02.09.02.65 and PrusaSlicer 2.9.8 (see the README files there); the
//!   numbers asserted for them are copied from those files.
//! - Arguments, preset resolution and output places: the CLI probes written in the task's
//!   Research (Bambu Studio needs full preset JSON and writes `plate_1.gcode`; PrusaSlicer
//!   resolves system presets only for installed printer models of its `--datadir`).
//! - Binary G-code layer count: the text G-code of the same slice has 100 `;LAYER_CHANGE`
//!   lines, and 20 mm / 0.2 mm = 100.
//! - Live slices: the analytic infill model of the T166 OrcaSlicer live check.
//!
//! The CLI tests run fake slicers (shell scripts) that write the recorded fixtures.

use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::process::{Command, Output as ProcOutput};

use cad_cli::slice::{
    bambu_preset, default_locations, find_slicer, find_slicer_of, kind_of, parse_bambu_gcode,
    parse_log, parse_prusa_gcode, parse_prusa_output, prepare, Kind, Output, Presets, Slicer,
    Stats,
};
use serde_json::{json, Value};

const PRINTER: &str = "Bambu Lab X1 Carbon 0.4 nozzle";
const PROCESS: &str = "0.20mm Standard @BBL X1C";
const FILAMENT: &str = "Bambu PLA Basic @BBL X1C";
const MK4: &str = "Original Prusa MK4 0.4 nozzle";
const MK4_PRINT: &str = "0.20mm SPEED @MK4 0.4";
const MK4_PLA: &str = "Prusament PLA @PG";
const CUBE: &str = "result = box(20, 20, 20)\n";

fn fixtures(slicer: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures")
        .join(slicer)
}

fn fixture(slicer: &str, name: &str) -> String {
    std::fs::read_to_string(fixtures(slicer).join(name)).unwrap()
}

fn dir(test: &str) -> PathBuf {
    let d = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("slice_backends")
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

fn os(p: &Path) -> OsString {
    p.as_os_str().to_owned()
}

fn read_json(path: &Path) -> Value {
    serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap()
}

fn text(o: &ProcOutput) -> String {
    format!(
        "exit {:?}\nstdout:\n{}\nstderr:\n{}",
        o.status.code(),
        String::from_utf8_lossy(&o.stdout),
        String::from_utf8_lossy(&o.stderr)
    )
}

// ---- which slicer ----

#[test]
fn the_kind_comes_from_the_binary_name() {
    for (name, kind) in [
        ("orca-slicer", Kind::Orca),
        ("OrcaSlicer", Kind::Orca),
        ("bambu-studio", Kind::Bambu),
        ("BambuStudio", Kind::Bambu),
        ("prusa-slicer", Kind::Prusa),
        ("PrusaSlicer", Kind::Prusa),
        (
            "/Applications/PrusaSlicer.app/Contents/MacOS/PrusaSlicer",
            Kind::Prusa,
        ),
    ] {
        assert_eq!(kind_of(Path::new(name)).unwrap(), kind, "{name}");
    }
}

/// A script named `slicer` that prints `help` for `--help`.
#[cfg(unix)]
fn help_script(d: &Path, help: &str) -> PathBuf {
    let exe = d.join("slicer");
    touch(&exe, &format!("#!/bin/sh\nprintf '%s\\n' '{help}'\n"));
    make_executable(&exe);
    exe
}

#[cfg(unix)]
#[test]
fn an_unnamed_binary_is_identified_by_its_help() {
    // First lines of `--help` of the installed slicers (Research).
    for (help, kind) in [
        ("OrcaSlicer-2.5.4:", Kind::Orca),
        ("BambuStudio-02.09.02.65:", Kind::Bambu),
        (
            "PrusaSlicer-2.9.8 based on Slic3r (with GUI support)",
            Kind::Prusa,
        ),
    ] {
        let d = dir(&format!("help_{kind:?}"));
        let exe = help_script(&d, help);
        assert_eq!(kind_of(&exe).unwrap(), kind, "{help}");
        let s = find_slicer(Some(exe.as_os_str()), None, &[]).unwrap();
        assert_eq!(s.kind, kind);
    }
}

#[cfg(unix)]
#[test]
fn an_unknown_binary_is_a_clear_error() {
    let d = dir("help_unknown");
    let exe = help_script(&d, "Cura 5.0");
    let e = kind_of(&exe).unwrap_err();
    for w in [
        exe.to_str().unwrap(),
        "OrcaSlicer",
        "Bambu Studio",
        "PrusaSlicer",
    ] {
        assert!(e.contains(w), "must contain `{w}`: {e}");
    }
    let e = find_slicer(Some(exe.as_os_str()), None, &[]).unwrap_err();
    assert!(e.contains("CADAI_SLICER"), "{e}");
}

#[test]
fn search_order_is_orca_then_bambu_then_prusa() {
    let d = dir("order");
    let bin = d.join("bin");
    touch(&bin.join("prusa-slicer"), "");
    touch(&bin.join("bambu-studio"), "");
    let s = find_slicer(None, Some(bin.as_os_str()), &[]).unwrap();
    assert_eq!((s.kind, s.exe), (Kind::Bambu, bin.join("bambu-studio")));

    let only_prusa = d.join("only_prusa");
    touch(&only_prusa.join("PrusaSlicer"), "");
    let s = find_slicer(None, Some(only_prusa.as_os_str()), &[]).unwrap();
    assert_eq!(s.kind, Kind::Prusa);

    // An installed OrcaSlicer app wins over a PrusaSlicer on PATH.
    let orca_app = d.join("OrcaSlicer.app/Contents/MacOS/OrcaSlicer");
    touch(&orca_app, "");
    let s = find_slicer(
        None,
        Some(only_prusa.as_os_str()),
        std::slice::from_ref(&orca_app),
    )
    .unwrap();
    assert_eq!((s.kind, s.exe), (Kind::Orca, orca_app));
}

#[test]
fn one_slicer_kind_can_be_searched() {
    let d = dir("of_kind");
    let bin = d.join("bin");
    touch(&bin.join("orca-slicer"), "");
    touch(&bin.join("prusa-slicer"), "");
    let app = d.join("BambuStudio.app/Contents/MacOS/BambuStudio");
    touch(&app, "");
    let locations = [app.clone()];
    let p = find_slicer_of(Kind::Prusa, Some(bin.as_os_str()), &locations).unwrap();
    assert_eq!(p.exe, bin.join("prusa-slicer"));
    let b = find_slicer_of(Kind::Bambu, Some(bin.as_os_str()), &locations).unwrap();
    assert_eq!((b.kind, b.exe), (Kind::Bambu, app));
    assert_eq!(
        find_slicer_of(Kind::Bambu, Some(bin.as_os_str()), &[]),
        None
    );
}

#[test]
fn the_default_locations_hold_the_three_macos_apps_in_order() {
    let l = default_locations();
    let at = |p: &str| {
        l.iter()
            .position(|x| x == Path::new(p))
            .unwrap_or_else(|| panic!("missing {p}: {l:?}"))
    };
    let orca = at("/Applications/OrcaSlicer.app/Contents/MacOS/OrcaSlicer");
    let bambu = at("/Applications/BambuStudio.app/Contents/MacOS/BambuStudio");
    let prusa = at("/Applications/PrusaSlicer.app/Contents/MacOS/PrusaSlicer");
    assert!(orca < bambu && bambu < prusa, "{l:?}");
}

#[test]
fn no_slicer_names_all_three_with_install_hints() {
    let d = dir("none");
    let e = find_slicer(None, Some(d.as_os_str()), &[]).unwrap_err();
    for w in [
        "OrcaSlicer",
        "brew install --cask orcaslicer",
        "Bambu Studio",
        "brew install --cask bambu-studio",
        "https://github.com/bambulab/BambuStudio/releases",
        "PrusaSlicer",
        "brew install --cask prusaslicer",
        "https://github.com/prusa3d/PrusaSlicer/releases",
        "CADAI_SLICER",
    ] {
        assert!(e.contains(w), "must contain `{w}`: {e}");
    }
}

/// A fake Bambu Studio presets directory: `BBL.json` lists the presets; the leaves inherit
/// from common presets, like the app's `Resources/profiles`.
fn bambu_profiles(root: &Path) -> PathBuf {
    let p = root.join("profiles");
    touch(
        &p.join("BBL.json"),
        &json!({
            "name": "Bambulab",
            "machine_model_list": [{"name": "Bambu Lab X1 Carbon", "sub_path": "machine/Bambu Lab X1 Carbon.json"}],
            "machine_list": [
                {"name": "fdm_machine_common", "sub_path": "machine/fdm_machine_common.json"},
                {"name": PRINTER, "sub_path": "machine/x1c.json"}
            ],
            "process_list": [{"name": PROCESS, "sub_path": "process/std.json"}],
            "filament_list": [
                {"name": "fdm_filament_pla", "sub_path": "filament/fdm_filament_pla.json"},
                {"name": FILAMENT, "sub_path": "filament/pla.json"}
            ]
        })
        .to_string(),
    );
    let w = |sub: &str, v: Value| touch(&p.join("BBL").join(sub), &v.to_string());
    w(
        "machine/fdm_machine_common.json",
        json!({"type": "machine", "name": "fdm_machine_common", "from": "system",
               "instantiation": "false", "printable_area": ["0x0", "200x0", "200x200", "0x200"],
               "nozzle_diameter": ["0.4"]}),
    );
    w(
        "machine/x1c.json",
        json!({"type": "machine", "name": PRINTER, "inherits": "fdm_machine_common",
               "from": "system", "instantiation": "true",
               "printable_area": ["0x0", "256x0", "256x256", "0x256"]}),
    );
    w(
        "process/std.json",
        json!({"type": "process", "name": PROCESS, "from": "system", "instantiation": "true",
               "layer_height": "0.2"}),
    );
    w(
        "filament/fdm_filament_pla.json",
        json!({"type": "filament", "name": "fdm_filament_pla", "from": "system",
               "instantiation": "false", "filament_density": ["1.24"], "filament_type": ["PLA"]}),
    );
    w(
        "filament/pla.json",
        json!({"type": "filament", "name": FILAMENT, "inherits": "fdm_filament_pla",
               "from": "system", "instantiation": "true", "filament_density": ["1.26"]}),
    );
    p
}

#[test]
fn the_presets_of_a_bambu_and_a_prusa_app_are_found() {
    let d = dir("app_profiles");
    let exe = d.join("BambuStudio.app/Contents/MacOS/BambuStudio");
    touch(&exe, "");
    let res = d.join("BambuStudio.app/Contents/Resources");
    touch(&res.join("profiles/BBL.json"), "{}");
    std::fs::create_dir_all(res.join("profiles/BBL")).unwrap();
    let s = find_slicer(Some(exe.as_os_str()), None, &[]).unwrap();
    assert_eq!(s.kind, Kind::Bambu);
    assert_eq!(s.profiles.as_deref(), Some(res.join("profiles").as_path()));

    let exe = d.join("PrusaSlicer.app/Contents/MacOS/PrusaSlicer");
    touch(&exe, "");
    let profiles = d.join("PrusaSlicer.app/Contents/Resources/profiles");
    touch(&profiles.join("PrusaResearch.ini"), "");
    let s = find_slicer(Some(exe.as_os_str()), None, &[]).unwrap();
    assert_eq!(s.kind, Kind::Prusa);
    assert_eq!(s.profiles.as_deref(), Some(profiles.as_path()));
}

// ---- output kinds ----

#[test]
fn bgcode_is_an_output_kind() {
    assert_eq!(
        Output::of(Path::new("part.bgcode")).unwrap(),
        Output::Bgcode
    );
    let e = Output::of(Path::new("part.3mf")).unwrap_err();
    assert!(e.contains(".bgcode"), "{e}");
}

// ---- Bambu Studio presets and arguments ----

#[test]
fn a_bambu_system_preset_is_merged_with_what_it_inherits() {
    let d = dir("bambu_merge");
    let p = bambu_profiles(&d);
    assert_eq!(
        bambu_preset(&p, "machine", PRINTER).unwrap(),
        json!({"type": "machine", "name": PRINTER, "inherits": "", "from": "system",
               "instantiation": "true", "printable_area": ["0x0", "256x0", "256x256", "0x256"],
               "nozzle_diameter": ["0.4"]})
    );
    assert_eq!(
        bambu_preset(&p, "filament", FILAMENT).unwrap(),
        json!({"type": "filament", "name": FILAMENT, "inherits": "", "from": "system",
               "instantiation": "true", "filament_density": ["1.26"], "filament_type": ["PLA"]})
    );
}

#[test]
fn an_unknown_bambu_preset_is_a_clear_error() {
    let d = dir("bambu_unknown");
    let p = bambu_profiles(&d);
    let e = bambu_preset(&p, "process", "0.20mm Nope @BBL X1C").unwrap_err();
    for w in ["0.20mm Nope @BBL X1C", "process", "Bambu Studio"] {
        assert!(e.contains(w), "must contain `{w}`: {e}");
    }
    // A preset of another type is not found either.
    assert!(bambu_preset(&p, "process", PRINTER).is_err());
}

fn work_with_input(d: &Path, input: &str) -> (PathBuf, PathBuf) {
    let work = d.join("work");
    std::fs::create_dir_all(&work).unwrap();
    let input = work.join(input);
    touch(&input, "part");
    (work, input)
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

fn names(printer: &str, process: &str, filament: &str) -> Presets {
    Presets {
        printer: printer.to_string(),
        process: Some(process.to_string()),
        filaments: vec![filament.to_string()],
    }
}

#[test]
fn bambu_gets_merged_presets_and_no_orca_only_options() {
    let d = dir("bambu_args");
    let slicer = Slicer {
        exe: d.join("bambu-studio"),
        kind: Kind::Bambu,
        profiles: Some(bambu_profiles(&d)),
    };
    let (work, input) = work_with_input(&d, "part.3mf");
    let presets = names(PRINTER, PROCESS, FILAMENT);
    let args = prepare(&slicer, &presets, &work, &input, Output::GcodeThreeMf).unwrap();
    let expected: Vec<OsString> = vec![
        "--debug".into(),
        "2".into(),
        "--load-settings".into(),
        joined(&[work.join("printer.json"), work.join("process.json")]),
        "--load-filaments".into(),
        joined(&[work.join("filament_1.json")]),
        "--slice".into(),
        "0".into(),
        "--outputdir".into(),
        os(&work.join("out")),
        "--export-3mf".into(),
        "out.gcode.3mf".into(),
        os(&input),
    ];
    assert_eq!(args, expected);
    let p = slicer.profiles.as_deref().unwrap();
    assert_eq!(
        read_json(&work.join("printer.json")),
        bambu_preset(p, "machine", PRINTER).unwrap()
    );
    assert_eq!(
        read_json(&work.join("filament_1.json")),
        bambu_preset(p, "filament", FILAMENT).unwrap()
    );
}

#[test]
fn bambu_profile_files_are_passed_as_given() {
    let d = dir("bambu_files");
    let slicer = Slicer {
        exe: d.join("bambu-studio"),
        kind: Kind::Bambu,
        profiles: None,
    };
    let (work, input) = work_with_input(&d, "part.3mf");
    let mine = d.join("my printer.json");
    touch(&mine, r#"{"type":"machine","name":"mine","from":"User"}"#);
    let presets = Presets {
        printer: mine.to_str().unwrap().to_string(),
        ..Presets::default()
    };
    let args = prepare(&slicer, &presets, &work, &input, Output::Gcode).unwrap();
    let expected: Vec<OsString> = vec![
        "--debug".into(),
        "2".into(),
        "--load-settings".into(),
        os(&mine),
        "--slice".into(),
        "0".into(),
        "--outputdir".into(),
        os(&work.join("out")),
        os(&input),
    ];
    assert_eq!(args, expected);
}

#[test]
fn a_bambu_name_without_its_presets_is_a_clear_error() {
    let d = dir("bambu_no_profiles");
    let slicer = Slicer {
        exe: d.join("bambu-studio"),
        kind: Kind::Bambu,
        profiles: None,
    };
    let (work, input) = work_with_input(&d, "part.3mf");
    let e = prepare(
        &slicer,
        &names(PRINTER, PROCESS, FILAMENT),
        &work,
        &input,
        Output::Gcode,
    )
    .unwrap_err();
    for w in [PRINTER, "system presets", "profiles"] {
        assert!(e.contains(w), "must contain `{w}`: {e}");
    }
}

#[test]
fn orca_and_bambu_cannot_write_binary_gcode() {
    let d = dir("bambu_bgcode");
    for kind in [Kind::Orca, Kind::Bambu] {
        let slicer = Slicer {
            exe: d.join("slicer"),
            kind,
            profiles: None,
        };
        let (work, input) = work_with_input(&d, "part.3mf");
        let mine = d.join("printer.json");
        touch(&mine, "{}");
        let presets = Presets {
            printer: mine.to_str().unwrap().to_string(),
            ..Presets::default()
        };
        let e = prepare(&slicer, &presets, &work, &input, Output::Bgcode).unwrap_err();
        for w in [".bgcode", "PrusaSlicer", ".gcode.3mf"] {
            assert!(e.contains(w), "{kind:?}: must contain `{w}`: {e}");
        }
    }
}

// ---- PrusaSlicer presets and arguments ----

/// A fake PrusaSlicer presets directory with two vendor bundles.
fn prusa_profiles(root: &Path) -> PathBuf {
    let p = root.join("profiles");
    touch(
        &p.join("PrusaResearch.ini"),
        "# Prusa\n[vendor]\nname = Prusa Research\n\n\
         [printer_model:MK4]\nname = Original Prusa MK4\nvariants = 0.4; 0.6\ntechnology = FFF\n\n\
         [printer_model:MINI]\nname = Original Prusa MINI\nvariants = 0.4\n\n\
         [printer:Original Prusa MK4 0.4 nozzle]\nprinter_model = MK4\n",
    );
    touch(
        &p.join("Voron.ini"),
        "[printer_model:Voron_v2_250]\nvariants = 0.4; 0.6; 0.8\n",
    );
    touch(&p.join("PrusaResearch.idx"), "not a bundle");
    p
}

fn prusa(d: &Path) -> Slicer {
    Slicer {
        exe: d.join("prusa-slicer"),
        kind: Kind::Prusa,
        profiles: Some(prusa_profiles(d)),
    }
}

#[test]
fn prusa_names_go_through_a_datadir_with_every_printer_model_installed() {
    let d = dir("prusa_names");
    let slicer = prusa(&d);
    let (work, input) = work_with_input(&d, "part.stl");
    let presets = Presets {
        printer: MK4.to_string(),
        process: Some(MK4_PRINT.to_string()),
        filaments: vec![MK4_PLA.to_string(), "Generic PETG @PG".to_string()],
    };
    let args = prepare(&slicer, &presets, &work, &input, Output::Gcode).unwrap();
    let data = work.join("data");
    let expected: Vec<OsString> = vec![
        "--datadir".into(),
        os(&data),
        "--printer-profile".into(),
        MK4.into(),
        "--print-profile".into(),
        MK4_PRINT.into(),
        "--material-profile".into(),
        MK4_PLA.into(),
        "--material-profile".into(),
        "Generic PETG @PG".into(),
        "--no-binary-gcode".into(),
        "--export-gcode".into(),
        "--output".into(),
        os(&work.join("out/out.gcode")),
        os(&input),
    ];
    assert_eq!(args, expected);
    assert_eq!(
        std::fs::read_to_string(data.join("PrusaSlicer.ini")).unwrap(),
        "[filaments]\n\
         Prusament PLA @PG = 1\n\
         Generic PETG @PG = 1\n\
         \n\
         [vendor:PrusaResearch]\n\
         model:MK4 = 0.4;0.6\n\
         model:MINI = 0.4\n\
         \n\
         [vendor:Voron]\n\
         model:Voron_v2_250 = 0.4;0.6;0.8\n"
    );
    let vendor = data.join("vendor");
    let mut bundles: Vec<String> = std::fs::read_dir(&vendor)
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    bundles.sort();
    assert_eq!(bundles, ["PrusaResearch.ini", "Voron.ini"]);
    assert!(std::fs::read_to_string(vendor.join("Voron.ini"))
        .unwrap()
        .contains("Voron_v2_250"));
    assert!(work.join("out").is_dir());
}

#[test]
fn prusa_binary_gcode_is_asked_for_by_the_output_name() {
    let d = dir("prusa_bgcode");
    let (work, input) = work_with_input(&d, "part.stl");
    let args = prepare(
        &prusa(&d),
        &names(MK4, MK4_PRINT, MK4_PLA),
        &work,
        &input,
        Output::Bgcode,
    )
    .unwrap();
    let n = args.len();
    assert_eq!(
        args[n - 5..].to_vec(),
        vec![
            OsString::from("--binary-gcode"),
            "--export-gcode".into(),
            "--output".into(),
            os(&work.join("out/out.bgcode")),
            os(&input),
        ]
    );
}

#[test]
fn prusa_profile_files_are_loaded_in_order() {
    let d = dir("prusa_files");
    let (work, input) = work_with_input(&d, "part.stl");
    let printer = d.join("printer.ini");
    let print = d.join("print.ini");
    let pla = d.join("pla.ini");
    for f in [&printer, &print, &pla] {
        touch(f, "layer_height = 0.2\n");
    }
    let presets = Presets {
        printer: printer.to_str().unwrap().to_string(),
        process: Some(print.to_str().unwrap().to_string()),
        filaments: vec![pla.to_str().unwrap().to_string()],
    };
    let args = prepare(&prusa(&d), &presets, &work, &input, Output::Gcode).unwrap();
    let expected: Vec<OsString> = vec![
        "--load".into(),
        os(&printer),
        "--load".into(),
        os(&print),
        "--load".into(),
        os(&pla),
        "--no-binary-gcode".into(),
        "--export-gcode".into(),
        "--output".into(),
        os(&work.join("out/out.gcode")),
        os(&input),
    ];
    assert_eq!(args, expected);
    assert!(!work.join("data").exists());
}

#[test]
fn prusa_names_need_printer_process_and_filament() {
    let d = dir("prusa_incomplete");
    let (work, input) = work_with_input(&d, "part.stl");
    let only_printer = Presets {
        printer: MK4.to_string(),
        ..Presets::default()
    };
    let e = prepare(&prusa(&d), &only_printer, &work, &input, Output::Gcode).unwrap_err();
    for w in ["PrusaSlicer", "--process", "--filament"] {
        assert!(e.contains(w), "must contain `{w}`: {e}");
    }
}

#[test]
fn prusa_names_and_files_cannot_be_mixed() {
    let d = dir("prusa_mixed");
    let (work, input) = work_with_input(&d, "part.stl");
    let print = d.join("print.ini");
    touch(&print, "layer_height = 0.2\n");
    let presets = Presets {
        printer: MK4.to_string(),
        process: Some(print.to_str().unwrap().to_string()),
        filaments: vec![MK4_PLA.to_string()],
    };
    let e = prepare(&prusa(&d), &presets, &work, &input, Output::Gcode).unwrap_err();
    for w in ["PrusaSlicer", "names", "files", print.to_str().unwrap()] {
        assert!(e.contains(w), "must contain `{w}`: {e}");
    }
}

#[test]
fn prusa_names_without_its_presets_are_a_clear_error() {
    let d = dir("prusa_no_profiles");
    let (work, input) = work_with_input(&d, "part.stl");
    let slicer = Slicer {
        profiles: None,
        ..prusa(&d)
    };
    let e = prepare(
        &slicer,
        &names(MK4, MK4_PRINT, MK4_PLA),
        &work,
        &input,
        Output::Gcode,
    )
    .unwrap_err();
    for w in [MK4, "system presets", "profiles"] {
        assert!(e.contains(w), "must contain `{w}`: {e}");
    }
}

#[test]
fn prusa_cannot_write_a_print_job_3mf() {
    let d = dir("prusa_3mf");
    let (work, input) = work_with_input(&d, "part.stl");
    let e = prepare(
        &prusa(&d),
        &names(MK4, MK4_PRINT, MK4_PLA),
        &work,
        &input,
        Output::GcodeThreeMf,
    )
    .unwrap_err();
    for w in [".gcode.3mf", "PrusaSlicer", ".bgcode"] {
        assert!(e.contains(w), "must contain `{w}`: {e}");
    }
}

// ---- output parsing ----

#[test]
fn bambu_gcode_header_gives_time_layers_and_filament() {
    let (s, version) = parse_bambu_gcode(&fixture("bambustudio", "cube.gcode")).unwrap();
    // Header of the recorded file: total estimated time 9m 42s = 582 s. The volume line says
    // [cm^3] but holds mm³: 1398.61 mm · π · (1.75 mm / 2)² = 3364.0 mm³.
    assert_eq!(
        s,
        Stats {
            time_s: 582.0,
            layers: 100,
            length_mm: 1398.61,
            volume_mm3: 3364.06,
            weight_g: 4.24,
        }
    );
    assert_eq!(version.as_deref(), Some("BambuStudio 02.09.02.65"));
}

#[test]
fn a_gcode_without_a_bambu_header_is_an_error() {
    let e = parse_bambu_gcode("G1 X0 Y0\n").unwrap_err();
    assert!(e.contains("total layer number"), "{e}");
}

#[test]
fn bambu_console_output_gives_version_warnings_and_errors() {
    let l = parse_log(&fixture("bambustudio", "tee.stdout"));
    assert_eq!(l.version.as_deref(), Some("BambuStudio 02.09.02.65"));
    assert_eq!(
        l.warnings,
        vec![
            "It seems object Object_1 has floating cantilever. Please re-orient the object \
              or enable support generation."
                .to_string()
        ]
    );
    assert_eq!(l.errors, Vec::<String>::new());

    let l = parse_log(&fixture("bambustudio", "bad.stdout"));
    assert_eq!(l.warnings, Vec::<String>::new());
    assert_eq!(l.errors.len(), 1, "{:?}", l.errors);
    assert!(
        l.errors[0].starts_with("Layer height cannot exceed nozzle diameter"),
        "{:?}",
        l.errors
    );
}

/// Review check: Bambu Studio repeats a validation error as a bare console line and then
/// prints `run found error, exit`. Lines without a log prefix are not part of a log record
/// in its console output.
#[test]
fn bambu_bare_console_lines_stay_out_of_the_error() {
    let l = parse_log(&fixture("bambustudio", "bad.stdout"));
    assert_eq!(
        l.errors,
        vec!["Layer height cannot exceed nozzle diameter".to_string()]
    );
    let console = "[t] [0x1] [warning] [BambuStudio.cpp:8177 run] plate 1: found NON_CRITICAL \
                   slicing warnings: It seems object A has floating cantilever.\n\
                   run found error, exit\n";
    assert_eq!(
        parse_log(console).warnings,
        vec!["It seems object A has floating cantilever.".to_string()]
    );
}

#[test]
fn prusa_text_gcode_gives_time_layers_and_filament() {
    let (s, version) = parse_prusa_gcode(fixture("prusaslicer", "cube.gcode").as_bytes()).unwrap();
    // Comments of the recorded file: 17m 26s = 1046 s; 3.10 cm³; 100 `;LAYER_CHANGE` lines.
    assert_eq!(
        s,
        Stats {
            time_s: 1046.0,
            layers: 100,
            length_mm: 1289.94,
            volume_mm3: 3100.0,
            weight_g: 3.85,
        }
    );
    assert_eq!(version.as_deref(), Some("PrusaSlicer 2.9.8"));
}

#[test]
fn prusa_binary_gcode_gives_the_same_statistics() {
    let bytes = std::fs::read(fixtures("prusaslicer").join("cube.bgcode")).unwrap();
    let (s, version) = parse_prusa_gcode(&bytes).unwrap();
    // Metadata of the recorded file; the layers are in its compressed G-code blocks.
    assert_eq!(
        s,
        Stats {
            time_s: 1046.0,
            layers: 100,
            length_mm: 1289.94,
            volume_mm3: 3100.0,
            weight_g: 3.85,
        }
    );
    assert_eq!(version.as_deref(), Some("PrusaSlicer 2.9.8"));
}

#[test]
fn broken_prusa_gcode_is_an_error_not_a_panic() {
    let e = parse_prusa_gcode(b"G1 X0 Y0\n").unwrap_err();
    assert!(e.contains("estimated printing time"), "{e}");
    let bytes = std::fs::read(fixtures("prusaslicer").join("cube.bgcode")).unwrap();
    for cut in [3, 10, 30, 2000, bytes.len() - 7] {
        let e = parse_prusa_gcode(&bytes[..cut]).unwrap_err();
        assert!(e.contains("binary G-code"), "cut {cut}: {e}");
    }
}

#[test]
fn prusa_console_output_gives_warnings_and_errors() {
    let l = parse_prusa_output(&fixture("prusaslicer", "tee.stdout"));
    assert_eq!(
        l.warnings,
        vec![
            "Detected print stability issues: tee.stl Floating bridge anchors, Low bed \
              adhesion, Loose extrusions, Long bridging extrusions Consider enabling supports. \
              Also consider enabling brim."
                .to_string()
        ]
    );
    assert_eq!(l.errors, Vec::<String>::new());

    let l = parse_prusa_output(&fixture("prusaslicer", "bad.stdout"));
    assert_eq!(l.warnings, Vec::<String>::new());
    assert_eq!(
        l.errors,
        vec![
            "Printer profile 'No Such Printer 0.4 nozzle' wasn't found. Print profile \
              '0.20mm SPEED @MK4 0.4' wasn't found. Material profile 'Prusament PLA @PG' \
              wasn't found."
                .to_string()
        ]
    );
}

// ---- the command, with fake slicers ----

/// A fake Bambu Studio app (with presets) whose binary records its arguments and acts by
/// `FAKE_MODE`: `ok` writes the recorded cube output, `tee` also prints the recorded
/// warning, `bad` the recorded failure (exit 205).
#[cfg(unix)]
fn fake_bambu(d: &Path) -> PathBuf {
    let app = d.join("BambuStudio.app/Contents");
    let exe = app.join("MacOS/BambuStudio");
    std::fs::create_dir_all(app.join("Resources")).unwrap();
    std::fs::rename(
        bambu_profiles(&d.join("tmp")),
        app.join("Resources/profiles"),
    )
    .unwrap();
    let f = fixtures("bambustudio");
    let f = f.to_str().unwrap();
    let script = format!(
        r#"#!/bin/sh
: > "$FAKE_ARGS"
for a in "$@"; do printf '%s\n' "$a" >> "$FAKE_ARGS"; done
out=""; three=""
while [ $# -gt 0 ]; do
  case "$1" in
    --outputdir) out="$2"; shift 2 ;;
    --export-3mf) three="$2"; shift 2 ;;
    --debug|--load-settings|--load-filaments|--slice) shift 2 ;;
    *) shift ;;
  esac
done
case "$FAKE_MODE" in
  ok|tee)
    if [ "$FAKE_MODE" = tee ]; then cat '{f}/tee.stdout'; else cat '{f}/cube.stdout'; fi
    cp '{f}/cube.gcode' "$out/plate_1.gcode"
    if [ -n "$three" ]; then printf 'fake gcode 3mf\n' > "$out/$three"; fi
    exit 0 ;;
  bad)
    cat '{f}/bad.stdout'
    exit 205 ;;
esac
exit 3
"#
    );
    touch(&exe, &script);
    make_executable(&exe);
    exe
}

/// A fake PrusaSlicer app (with presets) whose binary records its arguments and its input,
/// and acts by `FAKE_MODE`: `ok` writes the recorded cube G-code (text or binary by the
/// output name) and prints the recorded warning, `empty` writes nothing and exits 0 (the
/// part is outside the bed), `bad` the recorded failure (exit 1).
#[cfg(unix)]
fn fake_prusa(d: &Path) -> PathBuf {
    let app = d.join("PrusaSlicer.app/Contents");
    let exe = app.join("MacOS/PrusaSlicer");
    std::fs::create_dir_all(app.join("Resources")).unwrap();
    std::fs::rename(
        prusa_profiles(&d.join("tmp")),
        app.join("Resources/profiles"),
    )
    .unwrap();
    let f = fixtures("prusaslicer");
    let f = f.to_str().unwrap();
    let script = format!(
        r#"#!/bin/sh
: > "$FAKE_ARGS"
for a in "$@"; do printf '%s\n' "$a" >> "$FAKE_ARGS"; done
out=""; input=""
while [ $# -gt 0 ]; do
  case "$1" in
    --output) out="$2"; shift 2 ;;
    --datadir|--printer-profile|--print-profile|--material-profile|--load) shift 2 ;;
    --*) shift ;;
    *) input="$1"; shift ;;
  esac
done
cp "$input" "$FAKE_INPUT"
case "$out" in
  /*) ;;
  *) echo "fake: no absolute --output" >&2; exit 4 ;;
esac
case "$FAKE_MODE" in
  ok)
    cat '{f}/tee.stdout'
    case "$out" in
      *.bgcode) cp '{f}/cube.bgcode' "$out" ;;
      *) cp '{f}/cube.gcode' "$out" ;;
    esac
    exit 0 ;;
  empty)
    echo 'All objects are outside of the print volume.'
    exit 0 ;;
  bad)
    cat '{f}/bad.stdout'
    exit 1 ;;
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
}

#[cfg(unix)]
fn run_fake(d: &Path, exe: &Path, mode: &str, args: &[&str]) -> Run {
    let part = d.join("cube.cad");
    touch(&part, CUBE);
    let args: Vec<String> = args
        .iter()
        .map(|a| a.replace("{d}", d.to_str().unwrap()))
        .collect();
    let out = Command::new(env!("CARGO_BIN_EXE_cad"))
        .arg("slice")
        .arg(&part)
        .args(&args)
        .env("CADAI_SLICER", exe)
        .env("FAKE_MODE", mode)
        .env("FAKE_ARGS", d.join("args.txt"))
        .env("FAKE_INPUT", d.join("input.part"))
        .output()
        .expect("run cad");
    let recorded = std::fs::read_to_string(d.join("args.txt")).unwrap_or_default();
    Run {
        out,
        args: recorded.lines().map(str::to_string).collect(),
    }
}

#[cfg(unix)]
#[test]
fn bambu_slice_writes_the_print_job_and_reports_it() {
    let d = dir("cli_bambu_ok");
    let exe = fake_bambu(&d);
    let r = run_fake(
        &d,
        &exe,
        "tee",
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
    // 1398.61 mm = 1.40 m; 3364.06 mm³ = 3.36 cm³.
    assert!(
        stdout.contains(
            "with BambuStudio 02.09.02.65: time 9m 42s, filament 4.24 g, 1.40 m, 3.36 cm³, \
             layers 100"
        ),
        "{t}"
    );
    assert!(
        stdout.contains("warning: It seems object Object_1 has floating cantilever."),
        "{t}"
    );
    assert_eq!(
        std::fs::read_to_string(d.join("cube.gcode.3mf")).unwrap(),
        "fake gcode 3mf\n"
    );
    let allowed = [
        "--debug",
        "--load-settings",
        "--load-filaments",
        "--slice",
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
fn bambu_slice_to_plain_gcode() {
    let d = dir("cli_bambu_gcode");
    let exe = fake_bambu(&d);
    let r = run_fake(
        &d,
        &exe,
        "ok",
        &["--printer", PRINTER, "-o", "{d}/cube.gcode"],
    );
    assert_eq!(r.out.status.code(), Some(0), "{}", text(&r.out));
    assert_eq!(
        std::fs::read(d.join("cube.gcode")).unwrap(),
        std::fs::read(fixtures("bambustudio").join("cube.gcode")).unwrap()
    );
}

#[cfg(unix)]
#[test]
fn a_failed_bambu_slice_shows_the_slicer_message() {
    let d = dir("cli_bambu_bad");
    let exe = fake_bambu(&d);
    let r = run_fake(
        &d,
        &exe,
        "bad",
        &["--printer", PRINTER, "-o", "{d}/cube.gcode"],
    );
    let t = text(&r.out);
    assert_eq!(r.out.status.code(), Some(1), "{t}");
    let stderr = String::from_utf8_lossy(&r.out.stderr);
    for w in ["205", "Layer height cannot exceed nozzle diameter"] {
        assert!(stderr.contains(w), "must contain `{w}`: {t}");
    }
    assert!(!d.join("cube.gcode").exists());
    // The slicer ran as Bambu Studio: Bambu Studio has no `--logfile` (Research).
    assert!(
        r.args.iter().any(|a| a == "--load-settings"),
        "{:?}",
        r.args
    );
    assert!(!r.args.iter().any(|a| a == "--logfile"), "{:?}", r.args);
}

#[cfg(unix)]
#[test]
fn prusa_slice_writes_gcode_and_reports_it() {
    let d = dir("cli_prusa_ok");
    let exe = fake_prusa(&d);
    let r = run_fake(
        &d,
        &exe,
        "ok",
        &[
            "--printer",
            MK4,
            "--process",
            MK4_PRINT,
            "--filament",
            MK4_PLA,
            "-o",
            "{d}/cube.gcode",
        ],
    );
    let t = text(&r.out);
    assert_eq!(r.out.status.code(), Some(0), "{t}");
    let stdout = String::from_utf8_lossy(&r.out.stdout);
    assert!(
        stdout.contains(
            "with PrusaSlicer 2.9.8: time 17m 26s, filament 3.85 g, 1.29 m, 3.10 cm³, \
             layers 100"
        ),
        "{t}"
    );
    assert!(
        stdout.contains("warning: Detected print stability issues:"),
        "{t}"
    );
    assert_eq!(
        std::fs::read(d.join("cube.gcode")).unwrap(),
        std::fs::read(fixtures("prusaslicer").join("cube.gcode")).unwrap()
    );
    // PrusaSlicer gets an STL: it centres a mesh file on the bed, but keeps the position of
    // a 3MF object (Research).
    let input = std::fs::read(d.join("input.part")).unwrap();
    assert!(
        input.len() > 84 && &input[0..4] != b"PK\x03\x04",
        "not an STL"
    );
    let allowed = [
        "--datadir",
        "--printer-profile",
        "--print-profile",
        "--material-profile",
        "--no-binary-gcode",
        "--export-gcode",
        "--output",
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
fn prusa_slice_to_binary_gcode() {
    let d = dir("cli_prusa_bgcode");
    let exe = fake_prusa(&d);
    let r = run_fake(
        &d,
        &exe,
        "ok",
        &[
            "--printer",
            MK4,
            "--process",
            MK4_PRINT,
            "--filament",
            MK4_PLA,
            "-o",
            "{d}/cube.bgcode",
        ],
    );
    let t = text(&r.out);
    assert_eq!(r.out.status.code(), Some(0), "{t}");
    assert!(
        String::from_utf8_lossy(&r.out.stdout).contains("layers 100"),
        "{t}"
    );
    assert_eq!(
        &std::fs::read(d.join("cube.bgcode")).unwrap()[0..4],
        b"GCDE"
    );
}

#[cfg(unix)]
#[test]
fn a_prusa_slice_without_gcode_is_an_error() {
    let d = dir("cli_prusa_empty");
    let exe = fake_prusa(&d);
    let r = run_fake(
        &d,
        &exe,
        "empty",
        &[
            "--printer",
            MK4,
            "--process",
            MK4_PRINT,
            "--filament",
            MK4_PLA,
            "-o",
            "{d}/cube.gcode",
        ],
    );
    let t = text(&r.out);
    assert_eq!(r.out.status.code(), Some(1), "{t}");
    let stderr = String::from_utf8_lossy(&r.out.stderr);
    for w in ["no G-code", "All objects are outside of the print volume."] {
        assert!(stderr.contains(w), "must contain `{w}`: {t}");
    }
}

#[cfg(unix)]
#[test]
fn a_failed_prusa_slice_shows_the_slicer_message() {
    let d = dir("cli_prusa_bad");
    let exe = fake_prusa(&d);
    let r = run_fake(
        &d,
        &exe,
        "bad",
        &[
            "--printer",
            "No Such Printer 0.4 nozzle",
            "--process",
            MK4_PRINT,
            "--filament",
            MK4_PLA,
            "-o",
            "{d}/cube.gcode",
        ],
    );
    let t = text(&r.out);
    assert_eq!(r.out.status.code(), Some(1), "{t}");
    let stderr = String::from_utf8_lossy(&r.out.stderr);
    for w in [
        "Printer profile 'No Such Printer 0.4 nozzle' wasn't found.",
        "No Such Printer 0.4 nozzle",
        "preset",
    ] {
        assert!(stderr.contains(w), "must contain `{w}`: {t}");
    }
    assert!(
        r.args.iter().any(|a| a == "--printer-profile"),
        "{:?}",
        r.args
    );
}

#[test]
fn help_names_the_three_slicers() {
    let o = Command::new(env!("CARGO_BIN_EXE_cad"))
        .arg("help")
        .output()
        .unwrap();
    let t = String::from_utf8_lossy(&o.stdout);
    for w in ["OrcaSlicer", "Bambu Studio", "PrusaSlicer", ".bgcode"] {
        assert!(t.contains(w), "must contain `{w}`: {t}");
    }
}

// ---- live slices ----

/// The filament volume of a 20 mm cube must be within 15 % of the infill model of the T166
/// OrcaSlicer live check (`tests/slice.rs`, `live_slice_of_a_20_mm_cube`):
/// V_model = 8000 − 0.8 · 18.32² · 18.6 = 3005.9 mm³; layers 20 mm / 0.2 mm = 100.
fn check_live_cube(o: &ProcOutput) {
    let t = text(o);
    assert_eq!(o.status.code(), Some(0), "{t}");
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
        "filament {v} mm³ vs model {model:.1} mm³: {t}"
    );
    assert_eq!(layers, 100, "{t}");
}

fn live(kind: Kind, test: &str, presets: [&str; 3], outs: &[&str]) {
    let path = std::env::var_os("PATH");
    let Some(slicer) = find_slicer_of(kind, path.as_deref(), &default_locations()) else {
        eprintln!("skip: {kind:?} is not installed");
        return;
    };
    let d = dir(test);
    let part = d.join("cube.cad");
    touch(&part, CUBE);
    for name in outs {
        let out = d.join(name);
        let o = Command::new(env!("CARGO_BIN_EXE_cad"))
            .arg("slice")
            .arg(&part)
            .args(["--printer", presets[0], "--process", presets[1]])
            .args(["--filament", presets[2], "-o"])
            .arg(&out)
            .args(["--timeout", "300"])
            .env("CADAI_SLICER", &slicer.exe)
            .output()
            .expect("run cad");
        check_live_cube(&o);
        assert!(out.is_file(), "{}", text(&o));
    }
}

#[test]
fn live_bambu_slice_of_a_20_mm_cube() {
    live(
        Kind::Bambu,
        "live_bambu",
        [PRINTER, PROCESS, FILAMENT],
        &["cube.gcode.3mf"],
    );
}

#[test]
fn live_prusa_slice_of_a_20_mm_cube() {
    live(
        Kind::Prusa,
        "live_prusa",
        [MK4, MK4_PRINT, MK4_PLA],
        &["cube.gcode", "cube.bgcode"],
    );
}
