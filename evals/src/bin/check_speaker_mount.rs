//! `check_speaker_mount <reference.json> <dir>`: scores the speaker-wall-mount STL outputs in
//! `dir` against the reference. Prints the score JSON. Exit 0 = all checks pass, 1 = scored
//! with failures, 2 = usage or reference error.

use std::path::Path;

use cad_evals::speaker_mount::check;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [reference, dir] = args.as_slice() else {
        eprintln!("usage: check_speaker_mount <reference.json> <dir with the STL outputs>");
        std::process::exit(2);
    };
    match check(Path::new(reference), Path::new(dir)) {
        Ok(score) => {
            println!("{}", score.to_json());
            std::process::exit(if score.passed() { 0 } else { 1 });
        }
        Err(e) => {
            eprintln!("check_speaker_mount: {e}");
            std::process::exit(2);
        }
    }
}
