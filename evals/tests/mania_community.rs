//! T120: community-confirmed ModelMania answers in `bench/modelmania/manifest.json`.
//!
//! Provenance of every value below: `bench/modelmania/community-answers.md` (research pass
//! 2026-12-18, frames of YouTube solution videos; video id and time in the report).
//! "Confirmed" there means two independent sources within 0.5 %. No value comes from cadai
//! or build123d.

use std::path::Path;

use serde_json::Value;

const PHASES: [&str; 2] = ["phase1", "phase2"];

/// (year, phase, quantity, value, alternative values) of each CONFIRMED row of the report.
const CONFIRMED: &[(u64, &str, &str, f64, &[f64])] = &[
    (2001, "phase1", "volume", 294095.006736, &[293608.45]),
    (2002, "phase1", "volume", 168393.66, &[168417.26]),
    (2003, "phase1", "volume", 138498.974963, &[138497.84]),
    (2004, "phase1", "volume", 57967.51, &[57965.63]),
    (2004, "phase2", "volume", 58998.518634, &[59035.15]),
    (2007, "phase1", "volume", 420836.731703, &[420915.929]),
    (2008, "phase1", "mass", 394.28, &[394.258188]),
    (2008, "phase2", "mass", 394.665339, &[394.66]),
    (2014, "phase1", "mass", 547.38, &[547.67]),
    (2015, "phase1", "mass", 130.21, &[]),
    (2016, "phase1", "mass", 235.49, &[]),
    (2017, "phase2", "mass", 164.27, &[]),
    (2018, "phase1", "mass", 231.11, &[231.12]),
    (2018, "phase2", "mass", 189.66, &[189.67]),
    (2019, "phase2", "mass", 126.51, &[126.5069]),
    (2020, "phase1", "mass", 182.93, &[182.89]),
    (2021, "phase1", "mass", 984.58, &[]),
];

/// (year, phase) of each candidate (one source, or sources that disagree): not scored.
const CANDIDATES: &[(u64, &str)] = &[
    (2000, "phase1"),
    (2000, "phase2"),
    (2001, "phase2"),
    (2003, "phase2"),
    (2005, "phase1"),
    (2005, "phase2"),
    (2006, "phase1"),
    (2006, "phase2"),
    (2007, "phase2"),
    (2011, "phase2"),
    (2012, "phase1"),
    (2012, "phase2"),
    (2013, "phase2"),
    (2015, "phase2"),
    (2016, "phase2"),
    (2017, "phase1"),
    (2020, "phase2"),
];

fn manifest() -> Value {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../bench/modelmania/manifest.json");
    serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap()
}

fn year(m: &Value, id: u64) -> &Value {
    m["years"]
        .as_array()
        .unwrap()
        .iter()
        .find(|y| y["year"] == id)
        .unwrap_or_else(|| panic!("{id}: no manifest row"))
}

fn tier(answer: &Value) -> &str {
    answer["tier"].as_str().unwrap_or("official")
}

fn close(a: f64, b: f64) -> bool {
    (a - b).abs() <= 1e-9 * b.abs()
}

#[test]
fn confirmed_values_are_scored_community_answers() {
    let m = manifest();
    for &(id, phase, quantity, value, alts) in CONFIRMED {
        let y = year(&m, id);
        let ctx = format!("{id} {phase} {quantity} {value}");
        let unit = if quantity == "mass" { "g" } else { "mm^3" };
        let answer = y["answers"][phase]
            .as_array()
            .and_then(|a| {
                a.iter().find(|a| {
                    a["quantity"] == quantity
                        && a["unit"] == unit
                        && a["value"].as_f64().is_some_and(|v| close(v, value))
                })
            })
            .unwrap_or_else(|| panic!("{ctx}: no such answer"));
        assert_eq!(tier(answer), "community", "{ctx}");
        assert_eq!(answer["provenance"], "community", "{ctx}");
        let listed: Vec<f64> = answer["alt_values"]
            .as_array()
            .map(|a| a.iter().map(|v| v.as_f64().unwrap()).collect())
            .unwrap_or_default();
        assert_eq!(listed.len(), alts.len(), "{ctx}: alt_values {listed:?}");
        for alt in alts {
            assert!(listed.iter().any(|v| close(*v, *alt)), "{ctx}: alt {alt}");
        }
        assert_eq!(y["benchmark_ready"][phase], true, "{ctx}");
    }
}

#[test]
fn every_answer_has_a_known_tier_and_community_sources() {
    let m = manifest();
    for y in m["years"].as_array().unwrap() {
        for phase in PHASES {
            for a in y["answers"][phase].as_array().into_iter().flatten() {
                let ctx = format!("{} {phase} {a}", y["year"]);
                let t = tier(a);
                assert!(["official", "community"].contains(&t), "{ctx}: tier");
                assert_eq!(a["provenance"], t, "{ctx}: provenance must match the tier");
                if t == "official" {
                    continue;
                }
                let sources = a["sources"].as_array().expect("community `sources`");
                assert!(!sources.is_empty(), "{ctx}: no sources");
                for s in sources {
                    let video = s["video"].as_str().unwrap_or_default();
                    assert!(
                        video.len() == 11
                            && video
                                .chars()
                                .all(|c| c.is_ascii_alphanumeric() || "-_".contains(c)),
                        "{ctx}: video id `{video}`"
                    );
                    for field in ["time", "channel"] {
                        let text = s[field].as_str().unwrap_or_default();
                        assert!(!text.trim().is_empty(), "{ctx}: source {field}");
                    }
                }
                let first = sources[0]["video"].as_str().unwrap();
                assert!(
                    a["source"].as_str().unwrap_or_default().contains(first),
                    "{ctx}: `source` is the first video"
                );
            }
        }
    }
}

#[test]
fn candidates_are_kept_apart_and_not_scored() {
    let m = manifest();
    for &(id, phase) in CANDIDATES {
        let y = year(&m, id);
        let ctx = format!("{id} {phase}");
        let candidates = y["candidate_answers"][phase]
            .as_array()
            .unwrap_or_else(|| panic!("{ctx}: no candidate_answers"));
        assert!(!candidates.is_empty(), "{ctx}: no candidate");
        for c in candidates {
            assert_eq!(c["provenance"], "community", "{ctx}: {c}");
            assert!(c["sources"].as_array().is_some_and(|s| !s.is_empty()));
        }
        let scored = y["answers"][phase]
            .as_array()
            .into_iter()
            .flatten()
            .any(|a| tier(a) == "community");
        let confirmed = CONFIRMED.iter().any(|c| c.0 == id && c.1 == phase);
        assert_eq!(scored, confirmed, "{ctx}: community answer in `answers`");
    }
}

#[test]
fn benchmark_ready_means_a_scorable_answer() {
    // Scorable: a mass in g for a year with a density, or a volume in mm³ (mm drawings).
    let m = manifest();
    for y in m["years"].as_array().unwrap() {
        let density = !y["material"]["density"]["value"].is_null();
        for phase in PHASES {
            let scorable = y["answers"][phase]
                .as_array()
                .into_iter()
                .flatten()
                .any(|a| {
                    (a["quantity"] == "mass" && a["unit"] == "g" && density)
                        || (a["quantity"] == "volume"
                            && a["unit"] == "mm^3"
                            && y["units"]["length"] == "mm")
                });
            assert_eq!(
                y["benchmark_ready"][phase] == true,
                scorable,
                "{} {phase}",
                y["year"]
            );
        }
    }
}
