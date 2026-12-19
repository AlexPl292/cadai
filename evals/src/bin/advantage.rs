//! `advantage <results-dir>` writes `advantage.json` and `advantage.md` (cadai vs build123d,
//! paired per run) into the bench results dir.

use std::path::PathBuf;

fn main() {
    let Some(dir) = std::env::args().nth(1).map(PathBuf::from) else {
        eprintln!("advantage: supply the results dir, e.g. `advantage bench/results`");
        std::process::exit(2);
    };
    if let Err(e) = cad_evals::advantage::write(&dir) {
        eprintln!("advantage: {e}");
        std::process::exit(1);
    }
    eprintln!(
        "advantage: wrote {}/advantage.md and advantage.json",
        dir.display()
    );
}
