//! `advantage <results-dir> [--readme <README.md>]` writes `advantage.json` and `advantage.md`
//! (cadai vs build123d and vs every other backend, paired per run) into the bench results
//! dir. With `--readme`, it also
//! rewrites the README benchmark block from the same report.

use std::path::PathBuf;

const USAGE: &str = "usage: `advantage bench/results [--readme README.md]`";

fn main() {
    let mut args = std::env::args().skip(1);
    let Some(dir) = args.next().map(PathBuf::from) else {
        eprintln!("advantage: supply the results dir; {USAGE}");
        std::process::exit(2);
    };
    let readme = match (args.next().as_deref(), args.next(), args.next()) {
        (None, ..) => None,
        (Some("--readme"), Some(path), None) => Some(PathBuf::from(path)),
        (Some(arg), ..) => {
            eprintln!("advantage: unexpected argument `{arg}` or a missing path; {USAGE}");
            std::process::exit(2);
        }
    };
    if let Err(e) = cad_evals::advantage::write(&dir) {
        eprintln!("advantage: {e}");
        std::process::exit(1);
    }
    eprintln!(
        "advantage: wrote {}/advantage.md and advantage.json",
        dir.display()
    );
    if let Some(readme) = readme {
        if let Err(e) = cad_evals::advantage::write_readme(&dir, &readme) {
            eprintln!("advantage: {e}");
            std::process::exit(1);
        }
        eprintln!(
            "advantage: wrote the benchmark block of {}",
            readme.display()
        );
    }
}
