//! T101: the ModelMania scorer reads every density unit of the manifest.

use std::path::Path;

use cad_evals::bench::mass_per_mm3;
use serde_json::{json, Value};

fn row(value: f64, unit: &str) -> Value {
    json!({
        "units": {"length": "mm", "mass": "g"},
        "material": {"name": "test", "density": {"value": value, "unit": unit}},
    })
}

fn close(actual: f64, expected: f64) -> bool {
    (actual - expected).abs() <= 1e-12 * expected
}

#[test]
fn every_manifest_density_converts() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../bench/modelmania/manifest.json");
    let manifest: Value = serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap();
    let mut checked = 0;
    for year in manifest["years"].as_array().unwrap() {
        if year["material"]["density"].is_null() {
            continue;
        }
        let density = mass_per_mm3(year);
        assert!(density.is_ok(), "{}: {density:?}", year["year"]);
        checked += 1;
    }
    // Manifest at T101: 2008-2014 and 2016-2026 record a density (18 years).
    assert!(checked >= 18, "{checked}");
}

#[test]
fn grams_per_cubic_centimetre() {
    // 1 cm³ = 1000 mm³, so 1 g/cm³ = 1e-3 g/mm³. 2009: 2.7 g/cm³ (manifest) → 2.7e-3 g/mm³.
    let density = mass_per_mm3(&row(2.7, "g/cm^3")).unwrap();
    assert!(close(density, 2.7e-3), "{density}");
}

#[test]
fn kilograms_per_cubic_metre() {
    // 1 kg = 1e3 g and 1 m³ = 1e9 mm³, so 1 kg/m³ = 1e-6 g/mm³.
    let density = mass_per_mm3(&row(7800.0, "kg/m^3")).unwrap();
    assert!(close(density, 7.8e-3), "{density}");
}

#[test]
fn unknown_unit_names_the_accepted_units() {
    let err = mass_per_mm3(&row(0.1, "lb/in^3")).unwrap_err();
    for part in ["lb/in^3", "kg/m^3", "g/cm^3"] {
        assert!(err.contains(part), "{part} missing: {err}");
    }
}
