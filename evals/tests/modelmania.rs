//! T013 acceptance checks: the ModelMania dataset (`bench/modelmania/`).
//!
//! These checks validate the shape and the rules of the dataset, not the answer values.
//! Provenance of the answer values: each answer in `manifest.json` names its own source URL
//! (official SolidWorks material or the community answer package). No value comes from cadai.

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use serde_json::Value;

const FIRST_YEAR: u64 = 2000;
/// Model Mania 2025 took place before this dataset was built, so the latest year is at least 2025.
const MIN_LATEST_YEAR: u64 = 2025;
const STATUSES: [&str; 3] = ["complete", "partial", "missing"];
const QUANTITIES: [&str; 2] = ["mass", "volume"];
const MASS_UNITS: [&str; 3] = ["g", "kg", "lb"];
const VOLUME_UNITS: [&str; 3] = ["mm^3", "cm^3", "in^3"];
const PROVENANCES: [&str; 2] = ["official", "community"];
const PHASES: [&str; 2] = ["phase1", "phase2"];
/// Two answers for the same quantity that differ by more than this (relative) are a disagreement.
const AGREE_REL: f64 = 0.001;

#[test]
fn official_2020_search() {
    let m = manifest();
    let y = years(&m).iter().find(|y| year_of(y) == 2020).unwrap();
    // SOLIDWORKS 2020 simulation annotation at 08:20.
    let a = &y["other_answers"]["phase2"][0];
    assert_eq!(a["quantity"], "factor_of_safety");
    assert_eq!(a["value"], 3.1);
    assert_eq!(a["provenance"], "official");
    assert_eq!(a["source"], "https://www.youtube.com/watch?v=a_O9pxy-7PU");
    assert!(a["where"].as_str().unwrap().contains("08:20"));
    assert!(y["notes"].to_string().contains("Mass Properties"));
    assert_no_official_mass_or_volume(y);
}

/// The official sources give no mass or volume for the year. Community answers may still
/// make a phase `benchmark_ready` (T120).
fn assert_no_official_mass_or_volume(y: &Value) {
    for phase in PHASES {
        assert!(
            answers(y, phase)
                .iter()
                .all(|a| a["provenance"] != "official"),
            "{} {phase}: official answer",
            year_of(y)
        );
    }
}

#[test]
fn official_2021_results() {
    let m = manifest();
    let y = years(&m).iter().find(|y| year_of(y) == 2021).unwrap();
    // SOLIDWORKS 2021 simulation plot at 07:23, Min FOS annotation.
    let results = y["other_answers"]["phase1"].as_array().unwrap();
    assert!(results.iter().any(|a| {
        a["quantity"] == "factor_of_safety"
            && a["value"] == 3.3
            && a["provenance"] == "official"
            && a["source"] == "https://www.youtube.com/watch?v=qWKEk5rGo-4"
            && a["where"].as_str().unwrap_or_default().contains("07:23")
    }));
    assert!(results.iter().any(|a| {
        a["quantity"] == "factor_of_safety" && a["value"] == 3.3 && a["provenance"] == "community"
    }));
    assert_no_official_mass_or_volume(y);
}

#[test]
fn official_2022_results() {
    let m = manifest();
    let y = years(&m).iter().find(|y| year_of(y) == 2022).unwrap();
    // SOLIDWORKS 2022 solution, Mass Properties at 06:42.
    for (quantity, value, unit) in [("mass", 128.69, "g"), ("volume", 16498.09, "mm^3")] {
        assert!(answers(y, "phase1").iter().any(|a| {
            a["quantity"] == quantity
                && a["value"] == value
                && a["unit"] == unit
                && a["provenance"] == "official"
                && a["source"] == "https://www.youtube.com/watch?v=2nJeZwyj4b0"
                && a["where"].as_str().unwrap_or_default().contains("06:42")
        }));
    }
    assert_eq!(y["benchmark_ready"]["phase1"], true);
    assert_eq!(y["benchmark_ready"]["phase2"], false);
    assert_eq!(y["status"], "partial");
}

#[test]
fn official_2023_results() {
    let m = manifest();
    let y = years(&m).iter().find(|y| year_of(y) == 2023).unwrap();
    // SOLIDWORKS in-person results slide and Phase 2 Mass Properties dialog.
    for (phase, quantity, value, unit, time) in [
        ("phase1", "mass", 337.97, "g", "04:47:42.6"),
        ("phase2", "mass", 356.27, "g", "04:47:42.6"),
        ("phase2", "volume", 45675.53, "mm^3", "04:47:40"),
    ] {
        assert!(answers(y, phase).iter().any(|a| {
            a["quantity"] == quantity
                && a["value"] == value
                && a["unit"] == unit
                && a["provenance"] == "official"
                && a["source"] == "https://www.youtube.com/live/1-0WZAooSt8?t=16862"
                && a["where"].as_str().unwrap_or_default().contains(time)
        }));
        assert_eq!(y["benchmark_ready"][phase], true);
    }
    assert_eq!(y["status"], "complete");
}

#[test]
fn official_2024_results() {
    let m = manifest();
    let y = years(&m).iter().find(|y| year_of(y) == 2024).unwrap();
    // SOLIDWORKS Model Mania 2024 results slide at 49:38.
    for (phase, grams) in [("phase1", 155.58), ("phase2", 201.62)] {
        assert!(answers(y, phase).iter().any(|a| {
            a["quantity"] == "mass"
                && a["value"] == grams
                && a["unit"] == "g"
                && a["provenance"] == "official"
                && a["source"] == "https://www.youtube.com/watch?v=g-Ug-AsdfAI&t=2600s"
                && a["where"].as_str().unwrap_or_default().contains("49:38")
        }));
        assert_eq!(y["benchmark_ready"][phase], true);
    }
    assert_eq!(y["status"], "complete");
}

#[test]
fn official_2025_results() {
    let m = manifest();
    let y = years(&m).iter().find(|y| year_of(y) == 2025).unwrap();
    // SOLIDWORKS Mass Properties dialogs at the indicated video timestamps.
    for (phase, time, mass, volume) in [
        ("phase1", "07:43", 2691.85, 345108.85),
        ("phase2", "10:50", 2483.33, 318375.44),
    ] {
        for (quantity, value, unit) in [("mass", mass, "g"), ("volume", volume, "mm^3")] {
            assert!(answers(y, phase).iter().any(|a| {
                a["quantity"] == quantity
                    && a["value"] == value
                    && a["unit"] == unit
                    && a["provenance"] == "official"
                    && a["source"] == "https://youtu.be/kMMrqlKi_zk"
                    && a["where"].as_str().unwrap_or_default().contains(time)
            }));
        }
        assert_eq!(y["benchmark_ready"][phase], true);
    }
    assert_eq!(y["status"], "complete");
}

#[test]
fn official_2026_results() {
    let m = manifest();
    let y = years(&m).iter().find(|y| year_of(y) == 2026).unwrap();
    // SOLIDWORKS Model Mania 2026 results slide, https://youtu.be/UrFIXB3230w?t=625
    for (phase, grams) in [("phase1", 300.90), ("phase2", 248.21)] {
        assert!(answers(y, phase).iter().any(|a| {
            a["quantity"] == "mass"
                && a["value"] == grams
                && a["unit"] == "g"
                && a["provenance"] == "official"
                && a["source"] == "https://youtu.be/UrFIXB3230w"
                && a["where"].as_str().unwrap_or_default().contains("10:25")
        }));
        assert_eq!(y["benchmark_ready"][phase], true);
    }
    assert_eq!(y["status"], "complete");
}

#[test]
fn readme_matches_manifest() {
    let m = manifest();
    let rows = years(&m);
    let readme = fs::read_to_string(mm_dir().join("README.md")).unwrap();
    let counts = STATUSES.map(|s| rows.iter().filter(|y| y["status"] == s).count());
    let [complete, partial, missing] = counts;
    let total = rows.len();
    assert!(readme.contains(&format!(
        "{total} years: {complete} complete, {partial} partial, {missing} missing."
    )));
    for (i, phase) in PHASES.iter().enumerate() {
        let list = rows
            .iter()
            .filter(|y| y["benchmark_ready"][phase] == true)
            .map(|y| year_of(y).to_string())
            .collect::<Vec<_>>()
            .join(", ");
        assert!(readme.contains(&format!("Phase {} scorable: {list}.", i + 1)));
    }
}

fn repo() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

fn mm_dir() -> PathBuf {
    repo().join("bench/modelmania")
}

fn manifest() -> Value {
    let path = mm_dir().join("manifest.json");
    let text =
        fs::read_to_string(&path).unwrap_or_else(|e| panic!("cannot read {}: {e}", path.display()));
    serde_json::from_str(&text).unwrap_or_else(|e| panic!("manifest.json is not JSON: {e}"))
}

fn years(m: &Value) -> &Vec<Value> {
    m["years"]
        .as_array()
        .expect("manifest.years must be an array")
}

fn year_of(y: &Value) -> u64 {
    y["year"]
        .as_u64()
        .expect("year entry needs a numeric `year`")
}

fn str_field<'a>(v: &'a Value, key: &str, ctx: &str) -> &'a str {
    v[key]
        .as_str()
        .unwrap_or_else(|| panic!("{ctx}: `{key}` must be a string"))
}

fn is_https(s: &str) -> bool {
    s.starts_with("https://") && s.len() > "https://".len() && !s.contains(char::is_whitespace)
}

fn drawings(y: &Value) -> Vec<&Value> {
    y["sources"]["drawings"]
        .as_array()
        .map(|a| a.iter().collect())
        .unwrap_or_default()
}

fn answers<'a>(y: &'a Value, phase: &str) -> Vec<&'a Value> {
    y["answers"][phase]
        .as_array()
        .map(|a| a.iter().collect())
        .unwrap_or_default()
}

#[test]
fn manifest_lists_every_year_once_in_order() {
    let m = manifest();
    let latest = m["latest_year"]
        .as_u64()
        .expect("manifest needs `latest_year`");
    assert!(
        latest >= MIN_LATEST_YEAR,
        "latest_year {latest} < {MIN_LATEST_YEAR}"
    );
    let got: Vec<u64> = years(&m).iter().map(year_of).collect();
    let want: Vec<u64> = (FIRST_YEAR..=latest).collect();
    assert_eq!(
        got, want,
        "years must be exactly {FIRST_YEAR}..={latest}, ascending"
    );
}

#[test]
fn every_year_has_a_status_with_a_reason() {
    let m = manifest();
    for y in years(&m) {
        let ctx = format!("year {}", year_of(y));
        let status = str_field(y, "status", &ctx);
        assert!(STATUSES.contains(&status), "{ctx}: bad status `{status}`");
        let reason = str_field(y, "status_reason", &ctx);
        assert!(!reason.trim().is_empty(), "{ctx}: empty status_reason");
    }
}

#[test]
fn answers_are_well_formed_and_sourced() {
    let m = manifest();
    for y in years(&m) {
        for phase in PHASES {
            for a in answers(y, phase) {
                let ctx = format!("year {} {phase} answer {a}", year_of(y));
                let q = str_field(a, "quantity", &ctx);
                assert!(QUANTITIES.contains(&q), "{ctx}: bad quantity `{q}`");
                let unit = str_field(a, "unit", &ctx);
                let units: &[&str] = if q == "mass" {
                    &MASS_UNITS
                } else {
                    &VOLUME_UNITS
                };
                assert!(units.contains(&unit), "{ctx}: bad unit `{unit}` for {q}");
                let v = a["value"].as_f64().expect("answer value must be a number");
                assert!(v.is_finite() && v > 0.0, "{ctx}: value must be > 0");
                let p = str_field(a, "provenance", &ctx);
                assert!(PROVENANCES.contains(&p), "{ctx}: bad provenance `{p}`");
                let src = str_field(a, "source", &ctx);
                assert!(is_https(src), "{ctx}: source must be an https URL");
            }
        }
    }
}

#[test]
fn complete_years_have_drawings_material_units_and_both_answers() {
    let m = manifest();
    for y in years(&m) {
        if y["status"] != "complete" {
            continue;
        }
        let ctx = format!("year {} (complete)", year_of(y));
        assert!(!drawings(y).is_empty(), "{ctx}: no drawings");
        for phase in PHASES {
            assert!(!answers(y, phase).is_empty(), "{ctx}: no {phase} answer");
        }
        let material = str_field(&y["material"], "name", &ctx);
        assert!(!material.trim().is_empty(), "{ctx}: empty material name");
        let rho = y["material"]["density"]["value"].as_f64();
        assert!(
            rho.is_some_and(|r| r > 0.0),
            "{ctx}: material.density.value must be > 0"
        );
        str_field(&y["material"]["density"], "unit", &ctx);
        let length = str_field(&y["units"], "length", &ctx);
        assert!(["mm", "in"].contains(&length), "{ctx}: bad length unit");
    }
}

#[test]
fn drawing_entries_have_https_urls_and_safe_unique_file_names() {
    let m = manifest();
    for y in years(&m) {
        let ctx = format!("year {}", year_of(y));
        let mut names = BTreeSet::new();
        for d in drawings(y) {
            let url = str_field(d, "url", &ctx);
            assert!(is_https(url), "{ctx}: drawing url `{url}` is not https");
            let file = str_field(d, "file", &ctx);
            assert!(
                !file.is_empty()
                    && !file.starts_with('.')
                    && file
                        .chars()
                        .all(|c| c.is_ascii_alphanumeric() || "._-".contains(c)),
                "{ctx}: unsafe drawing file name `{file}`"
            );
            assert!(names.insert(file), "{ctx}: duplicate drawing file `{file}`");
            let phase = &d["phase"];
            assert!(
                phase == 1 || phase == 2 || phase == "both",
                "{ctx}: drawing phase must be 1, 2 or \"both\", got {phase}"
            );
        }
        for v in y["sources"]["solution_videos"]
            .as_array()
            .into_iter()
            .flatten()
        {
            let url = v.as_str().expect("solution video must be a string");
            assert!(is_https(url), "{ctx}: video url `{url}` is not https");
        }
    }
}

#[test]
fn conflicting_answers_are_recorded_as_disagreements() {
    let m = manifest();
    for y in years(&m) {
        let has_note = y["disagreements"].as_array().is_some_and(|a| {
            a.iter()
                .any(|d| d.as_str().is_some_and(|s| !s.trim().is_empty()))
        });
        for phase in PHASES {
            let a = answers(y, phase);
            for (i, x) in a.iter().enumerate() {
                for z in &a[i + 1..] {
                    if x["quantity"] != z["quantity"] || x["unit"] != z["unit"] {
                        continue;
                    }
                    let (vx, vz) = (x["value"].as_f64().unwrap(), z["value"].as_f64().unwrap());
                    let rel = (vx - vz).abs() / vx.abs().max(vz.abs());
                    assert!(
                        rel <= AGREE_REL || has_note,
                        "year {} {phase}: answers {vx} and {vz} differ but `disagreements` is empty",
                        year_of(y)
                    );
                }
            }
        }
    }
}

#[test]
fn every_year_has_a_task_file_pointing_at_its_local_drawings() {
    let m = manifest();
    for y in years(&m) {
        let year = year_of(y);
        let path = mm_dir().join(format!("{year}/task.md"));
        let text = fs::read_to_string(&path)
            .unwrap_or_else(|e| panic!("cannot read {}: {e}", path.display()));
        if y["status"] != "missing" {
            assert!(
                text.contains("## Phase 1"),
                "{year}: task.md lacks `## Phase 1`"
            );
            assert!(
                text.contains("## Phase 2"),
                "{year}: task.md lacks `## Phase 2`"
            );
        }
        for d in drawings(y) {
            let local = format!("data/{year}/{}", d["file"].as_str().unwrap());
            assert!(
                text.contains(&local),
                "{year}: task.md does not point at `{local}`"
            );
        }
    }
}

#[test]
fn task_files_do_not_reveal_the_answers() {
    let m = manifest();
    for y in years(&m) {
        let year = year_of(y);
        let Ok(text) = fs::read_to_string(mm_dir().join(format!("{year}/task.md"))) else {
            panic!("{year}: task.md missing");
        };
        for phase in PHASES {
            for a in answers(y, phase) {
                let shown = a["value"].to_string();
                // Short numbers (e.g. "12") also occur as dimensions; only longer ones identify an answer.
                if shown.chars().filter(char::is_ascii_digit).count() >= 4 {
                    assert!(
                        !text.contains(&shown),
                        "{year}: task.md contains the {phase} answer {shown}"
                    );
                }
            }
        }
    }
}

fn fetch(args: &[&str]) -> std::process::Output {
    Command::new(repo().join("scripts/fetch-modelmania.sh"))
        .args(args)
        .current_dir(repo())
        .output()
        .expect("cannot run scripts/fetch-modelmania.sh")
}

#[test]
fn fetch_script_dry_run_plans_every_drawing() {
    let m = manifest();
    let mut want = Vec::new();
    for y in years(&m) {
        for d in drawings(y) {
            want.push(format!(
                "{} -> bench/modelmania/data/{}/{}",
                d["url"].as_str().unwrap(),
                year_of(y),
                d["file"].as_str().unwrap()
            ));
        }
    }
    assert!(!want.is_empty(), "manifest has no drawings");
    let out = fetch(&["--dry-run"]);
    assert!(
        out.status.success(),
        "dry run failed: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let got: Vec<String> = String::from_utf8_lossy(&out.stdout)
        .lines()
        .map(str::to_owned)
        .collect();
    assert_eq!(got, want);
}

#[test]
fn fetch_script_dry_run_filters_by_year() {
    let m = manifest();
    let y = years(&m)
        .iter()
        .find(|y| !drawings(y).is_empty())
        .expect("no year with drawings");
    let year = year_of(y).to_string();
    let out = fetch(&["--dry-run", &year]);
    assert!(out.status.success());
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert_eq!(stdout.lines().count(), drawings(y).len());
    assert!(stdout
        .lines()
        .all(|l| l.contains(&format!("/data/{year}/"))));
}

#[test]
fn fetch_script_rejects_an_unknown_year() {
    let out = fetch(&["--dry-run", "1999"]);
    assert!(!out.status.success(), "year 1999 must be rejected");
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(err.contains("1999"), "error must name the year: {err}");
}

#[test]
fn drawings_stay_out_of_git() {
    let ignored = Command::new("git")
        .args(["check-ignore", "-q", "bench/modelmania/data/2000/x.pdf"])
        .current_dir(repo())
        .status()
        .expect("git");
    assert!(
        ignored.success(),
        "bench/modelmania/data/ must be gitignored"
    );
    let tracked = Command::new("git")
        .args(["ls-files", "bench/modelmania"])
        .current_dir(repo())
        .output()
        .expect("git");
    let binary = [
        ".pdf", ".png", ".jpg", ".jpeg", ".gif", ".zip", ".sldprt", ".sldasm", ".slddrw",
    ];
    for f in String::from_utf8_lossy(&tracked.stdout).lines() {
        let lower = f.to_ascii_lowercase();
        assert!(
            !lower.contains("/data/") && !binary.iter().any(|b| lower.ends_with(b)),
            "SolidWorks material must not be committed: {f}"
        );
    }
}

/// Runs the fetch script on a scratch manifest whose drawings are local `file://` sources.
/// Returns the script output and the scratch data dir.
fn fetch_scratch(name: &str, sources: &[(&str, &[u8])]) -> (std::process::Output, PathBuf) {
    let dir = std::env::temp_dir().join(format!("cadai-mm-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    let mut drawings = Vec::new();
    for (file, bytes) in sources {
        let src = dir.join(format!("src-{file}"));
        fs::write(&src, bytes).unwrap();
        drawings.push(serde_json::json!({
            "phase": 1, "url": format!("file://{}", src.display()), "file": file
        }));
    }
    let manifest = serde_json::json!({
        "latest_year": 2000,
        "years": [{"year": 2000, "sources": {"drawings": drawings}}]
    });
    let manifest_path = dir.join("manifest.json");
    fs::write(&manifest_path, manifest.to_string()).unwrap();
    let data = dir.join("data");
    let out = Command::new(repo().join("scripts/fetch-modelmania.sh"))
        .env("MODELMANIA_MANIFEST", &manifest_path)
        .env("MODELMANIA_DATA", &data)
        .current_dir(repo())
        .output()
        .expect("cannot run scripts/fetch-modelmania.sh");
    (out, data)
}

#[test]
fn fetch_script_does_not_keep_an_html_page_as_a_drawing() {
    // A host that answers 200 with an HTML page (login, quota, virus-scan notice) instead of the file.
    let html = b"<!DOCTYPE html><html><body>Google Drive - can't scan this file</body></html>";
    let (out, data) = fetch_scratch("html", &[("phase1.pdf", html)]);
    assert!(
        !out.status.success(),
        "an HTML download must fail the fetch"
    );
    assert!(
        !data.join("2000/phase1.pdf").exists(),
        "the HTML page must not be saved as the drawing"
    );
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(
        err.contains("phase1.pdf"),
        "error must name the file: {err}"
    );
}

#[test]
fn fetch_script_keeps_a_real_drawing() {
    let pdf = b"%PDF-1.4\n%fake but typed as pdf\n";
    let (out, data) = fetch_scratch("pdf", &[("phase1.pdf", pdf)]);
    assert!(
        out.status.success(),
        "fetch failed: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert_eq!(fs::read(data.join("2000/phase1.pdf")).unwrap(), pdf);
}
