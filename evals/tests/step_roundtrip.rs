//! T143: every golden part survives the STEP round trip (export, re-read, compare validity,
//! solid count, volume and bbox; tolerances and their reason in `cad_kernel::step_check`).

use std::fs;
use std::path::Path;

use cad_kernel::step_check::step_roundtrip;
use cad_kernel::{Kernel, OcctKernel};

#[test]
fn every_golden_part_round_trips_through_step() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("parts");
    let out = std::env::temp_dir().join(format!("cadai-t143-golden-{}", std::process::id()));
    let _ = fs::remove_dir_all(&out);
    fs::create_dir_all(&out).unwrap();
    let kernel = OcctKernel;
    let mut names: Vec<String> = fs::read_dir(&root)
        .unwrap()
        .flatten()
        .filter(|e| e.path().join("model.cad").is_file())
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    assert!(names.len() >= 20, "golden parts found: {names:?}");
    let mut failures = Vec::new();
    for name in &names {
        let src = fs::read_to_string(root.join(name).join("model.cad")).unwrap();
        let model = match cad_lang::eval(&kernel, &src) {
            Ok(m) => m,
            Err(e) => {
                failures.push(format!("{name}: model does not evaluate: {}", e.message));
                continue;
            }
        };
        let path = out.join(format!("{name}.step"));
        if let Err(e) = kernel.export_step(model.result(), &path) {
            failures.push(format!("{name}: export: {e}"));
            continue;
        }
        if let Err(e) = step_roundtrip(&kernel, model.result(), &path) {
            failures.push(format!("{name}: {e}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
