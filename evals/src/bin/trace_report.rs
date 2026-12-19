//! `trace_report <trace.json>...` prints per-backend sums of bench session traces
//! (`bench/results/trace-<date>.json`): calls, evals, chars read from docs and other tool output.

fn run(paths: &[String]) -> Result<String, String> {
    if paths.is_empty() {
        return Err("supply trace files, e.g. `trace_report bench/results/trace-*.json`".into());
    }
    let mut traces = Vec::new();
    for path in paths {
        let bytes = std::fs::read(path).map_err(|e| format!("{path}: {e}"))?;
        traces.push(serde_json::from_slice(&bytes).map_err(|e| format!("{path}: {e}"))?);
    }
    Ok(cad_evals::trace::markdown(&cad_evals::trace::summary(
        &traces,
    )?))
}

fn main() {
    let paths: Vec<String> = std::env::args().skip(1).collect();
    match run(&paths) {
        Ok(text) => print!("{text}"),
        Err(e) => {
            eprintln!("trace_report: {e}");
            std::process::exit(1);
        }
    }
}
