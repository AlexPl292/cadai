//! `trace_report <trace.json>...` prints per-backend sums of bench session traces
//! (`bench/results/trace-<date>.json`): calls, evals, chars read from docs and other tool output;
//! then the calls of each program and the look-around calls (no cad/bench-python run, no write);
//! then the failed calls and the calls per diagnostic (`<level> <op>`, with `/<cause>` for
//! fillet, chamfer, `max_fillet`, `polyline` and `polygon` messages); then the calls per
//! message template of `other` diagnostics (`<level> <op>/other: <template>`); then the calls
//! of `edges-fail-alone` diagnostics per edge kinds and radius ratio bucket.

fn run(paths: &[String]) -> Result<String, String> {
    if paths.is_empty() {
        return Err("supply trace files, e.g. `trace_report bench/results/trace-*.json`".into());
    }
    let mut traces = Vec::new();
    for path in paths {
        let bytes = std::fs::read(path).map_err(|e| format!("{path}: {e}"))?;
        traces.push(serde_json::from_slice(&bytes).map_err(|e| format!("{path}: {e}"))?);
    }
    use cad_evals::trace::{
        diagnostic_markdown, diagnostic_summary, fail_alone_markdown, fail_alone_summary, markdown,
        program_markdown, program_summary, summary, template_markdown, template_summary,
    };
    Ok(format!(
        "{}\n{}\n{}\n{}\n{}",
        markdown(&summary(&traces)?),
        program_markdown(&program_summary(&traces)?),
        diagnostic_markdown(&diagnostic_summary(&traces)?),
        template_markdown(&template_summary(&traces)?),
        fail_alone_markdown(&fail_alone_summary(&traces)?)
    ))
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
