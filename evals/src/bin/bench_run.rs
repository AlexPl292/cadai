//! Host side of `scripts/bench.sh`.
//!
//! `bench_run measure-cad <model.cad>` prints the measurement JSON of a cadai model.
//! `bench_run check <suite> <backends>` checks the `run` arguments (before an install).
//! `bench_run run <tasks|modelmania|all> --root <repo> --date <date> [--limit N]
//! [--backends cadai,build123d[,text-to-cad]]` runs the suites; the last stdout line is the
//! summary. `--limit` caps the sessions of the run. Environment: `BENCH_AGENT` (claude|codex|fake),
//! `BENCH_AGENT_CMD`, `BENCH_MEASURE`, `BENCH_TIMEOUT` (seconds, default 900), `CODEX_HOME`
//! (Codex session rollouts for per-call trace tokens, default `~/.codex`), `BENCH_T2C_HOME`
//! (the text-to-cad install with its `version` pin).

use std::path::PathBuf;
use std::time::Duration;

use cad_evals::bench::{check_suite, measure_cad, Config, Outcome};
use cad_evals::Backend;

fn run(args: &[String]) -> Result<(), String> {
    match args {
        [cmd, file] if cmd == "measure-cad" => {
            println!("{}", measure_cad(file.as_ref())?);
            Ok(())
        }
        [cmd, suite, backends] if cmd == "check" => {
            Backend::parse_list(backends)?;
            check_suite(suite).map(|_| ())
        }
        [cmd, suite, rest @ ..] if cmd == "run" => {
            let (mut root, mut date, mut limit) = (None, None, None);
            let mut backends = Backend::PAIR.to_vec();
            for pair in rest.chunks(2) {
                match pair {
                    [k, v] if k == "--root" => root = Some(PathBuf::from(v)),
                    [k, v] if k == "--date" => date = Some(v.clone()),
                    [k, v] if k == "--backends" => backends = Backend::parse_list(v)?,
                    [k, v] if k == "--limit" => {
                        limit = Some(v.parse().map_err(|_| format!("--limit: expected a count, got {v:?}"))?)
                    }
                    _ => return Err(format!("unexpected arguments {pair:?}")),
                }
            }
            let env = |key: &str| std::env::var(key).map_err(|_| format!("set {key}"));
            let timeout = match std::env::var("BENCH_TIMEOUT") {
                Ok(s) => s
                    .parse()
                    .map_err(|_| format!("BENCH_TIMEOUT: expected seconds, got {s:?}"))?,
                Err(_) => 900,
            };
            let config = Config {
                root: root.ok_or("supply --root <repo>")?,
                agent: env("BENCH_AGENT")?,
                agent_cmd: env("BENCH_AGENT_CMD")?.into(),
                measure_py: env("BENCH_MEASURE")?.into(),
                measure_cad: std::env::current_exe().map_err(|e| format!("current exe: {e}"))?,
                timeout: Duration::from_secs(timeout),
                limit,
                date: date.ok_or("supply --date <YYYY-MM-DD>")?,
                codex_home: match std::env::var_os("CODEX_HOME") {
                    Some(home) => home.into(),
                    None => PathBuf::from(std::env::var_os("HOME").unwrap_or_default()).join(".codex"),
                },
                backends,
                t2c_home: std::env::var_os("BENCH_T2C_HOME").map(PathBuf::from),
            };
            match config.run(suite)? {
                Outcome::Ran(summary) => println!("{summary}"),
                Outcome::Skipped(path) => println!("{suite} skipped: {} exists", path.display()),
            }
            Ok(())
        }
        _ => Err("usage: bench_run measure-cad <file.cad> | bench_run check <suite> <backends> | bench_run run <tasks|modelmania|all> --root <repo> --date <date> [--limit N] [--backends cadai,build123d[,text-to-cad]]".into()),
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if let Err(e) = run(&args) {
        eprintln!("bench_run: {e}");
        std::process::exit(1);
    }
}
