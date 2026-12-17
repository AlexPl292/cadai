//! Runs the golden part suite and prints one line per part. Exit code 1 on any failure.

use std::path::Path;
use std::process::ExitCode;

fn main() -> ExitCode {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("parts");
    let report = cad_evals::run_suite(&root, cad_evals::models());
    print!("{}", report.render());
    if report.ok() {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}
