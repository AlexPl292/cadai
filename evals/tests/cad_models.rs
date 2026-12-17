//! T005 acceptance check: the golden parts written in the model language (`model.cad`)
//! match their oracle `expected.json` (build123d 0.14.0) within the suite tolerances.

use std::fs;
use std::path::Path;

use cad_evals::{compare, Expected, TOLERANCES};
use cad_kernel::{Kernel, OcctKernel};

#[test]
fn cad_models_match_the_oracle() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("parts");
    let mut failures = Vec::new();
    for name in ["flanged_bushing", "plate_with_holes", "rounded_block"] {
        let dir = root.join(name);
        let src = fs::read_to_string(dir.join("model.cad")).unwrap();
        let expected =
            Expected::from_json(&fs::read_to_string(dir.join("expected.json")).unwrap()).unwrap();
        let model = match cad_lang::eval(&OcctKernel, &src) {
            Ok(m) => m,
            Err(e) => {
                failures.push(format!("{name}: {e}"));
                continue;
            }
        };
        let metrics = OcctKernel.metrics(model.result()).unwrap();
        for p in compare(&metrics, &expected, &TOLERANCES) {
            failures.push(format!("{name}: {p}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
